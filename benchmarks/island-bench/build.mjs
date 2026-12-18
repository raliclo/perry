// Builds the pages the benchmark compares, under dist/<backend>/<role>/:
//
//   web-legacy/new/app.html   app.ts compiled by the perry under test with
//                             --target web-legacy --web-layout split; React is
//                             lib/react.mjs, imported as the module global R.
//   web-legacy/old/app.html   the same, compiled by the baseline perry.
//   web-legacy/react/         app.ts bundled for the JS engine, React on
//                             globalThis.R before app.ts evaluates.
//   web/new/index.html        app-web.ts compiled with --target web; React is
//                             reached through the declare-function shims in
//                             src/web-shim.mjs, loaded before perry-host.js.
//   web/old/index.html        the same, compiled by the baseline perry.
//   web/react/                app-web.ts and the same shim, bundled for the
//                             JS engine.
//
// The two backends run slightly different app sources: `web` cannot read page
// objects or page globals, so app-web.ts reaches React through shims and keeps
// the line list in program state (see its header). Within a backend, the Perry
// pages and the twin run the same file.
//
// Legacy Perry pages are compiled with --minify, as the twins are minified by
// esbuild (`web` ignores --minify; its host script is written as is).
// dist/build.json lists every page with its perry's --version and sha256.
//
// Usage: node build.mjs --perry <bin> [--baseline <bin>]
//                       [--backends web-legacy,web]
//                       [--web-perry <bin>] [--web-baseline <bin>]
//                       [--runtime-dir <dir>] [--baseline-runtime-dir <dir>]
// --web-perry/--web-baseline default to --perry/--baseline; pass
// `--web-baseline=` to build the web pages without a baseline. The runtime
// dirs are PERRY_RUNTIME_DIR (the wasm32-wasip1 libperry_runtime.a) for the
// web compiles of the perry under test and of the baseline.
import { build } from "esbuild";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const here = dirname(fileURLToPath(import.meta.url));
const { values } = parseArgs({
  options: {
    perry: { type: "string", default: process.env.PERRY_BIN ?? "perry" },
    baseline: { type: "string", default: "" },
    backends: { type: "string", default: "web-legacy" },
    "web-perry": { type: "string" },
    "web-baseline": { type: "string" },
    "runtime-dir": { type: "string", default: process.env.PERRY_RUNTIME_DIR ?? "" },
    "baseline-runtime-dir": { type: "string" },
  },
});
const backends = values.backends.split(",");
for (const b of backends) {
  if (b !== "web-legacy" && b !== "web") throw new Error(`unknown backend ${b}`);
}

const dist = join(here, "dist");
rmSync(dist, { recursive: true, force: true });

const common = {
  bundle: true,
  format: "esm",
  minify: true,
  target: "es2022",
  platform: "browser",
  define: { "process.env.NODE_ENV": '"production"' },
  legalComments: "none",
  logLevel: "warning",
};
// No inline script or style: the server's CSP forbids both.
const html = (title, scripts, body = "") =>
  `<!DOCTYPE html>\n<html><head><meta charset="utf-8"><title>${title}</title>` +
  scripts.map((s) => `<script type="module" src="./${s}"></script>`).join("") +
  `</head><body>${body}</body></html>\n`;

const identity = new Map();
function perryInfo(bin) {
  if (!identity.has(bin)) {
    identity.set(bin, {
      bin,
      version: execFileSync(bin, ["--version"], { encoding: "utf8" }).trim(),
      sha256: createHash("sha256").update(readFileSync(bin)).digest("hex"),
    });
  }
  return identity.get(bin);
}

const pages = [];
const tmp = join(dist, ".tmp");
mkdirSync(tmp, { recursive: true });

if (backends.includes("web-legacy")) {
  const reactLib = join(tmp, "react-lib.mjs");
  await build({ ...common, entryPoints: [join(here, "src/react-entry.mjs")], outfile: reactLib });
  const twin = join(dist, "web-legacy/react");
  await build({ ...common, entryPoints: [join(here, "src/twin-entry.mjs")], outfile: join(twin, "twin.js") });
  writeFileSync(join(twin, "index.html"), html("island twin", ["twin.js"]));
  const legacy = (bin, role) => {
    const out = join(dist, "web-legacy", role);
    mkdirSync(join(out, "lib"), { recursive: true });
    copyFileSync(reactLib, join(out, "lib/react.mjs"));
    execFileSync(bin, [
      "compile", join(here, "app.ts"),
      "--target", "web-legacy",
      "--web-layout", "split",
      "--web-module", "R=./lib/react.mjs",
      "--minify",
      "-o", join(out, "app"),
    ], { stdio: "inherit" });
    pages.push({ id: `web-legacy/${role}`, backend: "web-legacy", role, path: `/web-legacy/${role}/app.html`, perry: perryInfo(bin) });
  };
  legacy(values.perry, "new");
  if (values.baseline) legacy(values.baseline, "old");
  pages.push({ id: "web-legacy/react", backend: "web-legacy", role: "react", path: "/web-legacy/react/index.html" });
}

if (backends.includes("web")) {
  const glue = join(tmp, "web-glue.js");
  await build({ ...common, entryPoints: [join(here, "src/web-shim.mjs")], outfile: glue });
  const twin = join(dist, "web/react");
  await build({ ...common, entryPoints: [join(here, "src/web-twin-entry.mjs")], outfile: join(twin, "twin.js") });
  writeFileSync(join(twin, "index.html"), html("island web twin", ["twin.js"]));
  const web = (bin, runtimeDir, role) => {
    const out = join(dist, "web", role);
    const env = { ...process.env };
    if (runtimeDir) env.PERRY_RUNTIME_DIR = runtimeDir;
    execFileSync(bin, ["compile", join(here, "app-web.ts"), "--target", "web", "-o", out], { stdio: "inherit", env });
    // Module scripts run in document order: the shims are on __ffiImports
    // before perry-host.js instantiates the program.
    copyFileSync(glue, join(out, "glue.js"));
    writeFileSync(join(out, "index.html"), html("island web", ["glue.js", "perry-host.js"], '<pre id="output"></pre>'));
    pages.push({ id: `web/${role}`, backend: "web", role, path: `/web/${role}/index.html`, perry: perryInfo(bin) });
  };
  web(values["web-perry"] ?? values.perry, values["runtime-dir"], "new");
  const webBaseline = values["web-baseline"] ?? values.baseline;
  if (webBaseline) web(webBaseline, values["baseline-runtime-dir"] ?? values["runtime-dir"], "old");
  pages.push({ id: "web/react", backend: "web", role: "react", path: "/web/react/index.html" });
}

rmSync(tmp, { recursive: true, force: true });
writeFileSync(join(dist, "build.json"), JSON.stringify({ backends, pages }, null, 2) + "\n");
for (const p of pages) {
  console.log(`${p.id}: ${p.path}${p.perry ? ` (${p.perry.version}, sha256 ${p.perry.sha256.slice(0, 12)})` : ""}`);
}
