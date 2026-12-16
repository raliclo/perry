// Builds the two pages the benchmark compares, under dist/:
//   dist/perry/app.html   app.ts compiled by Perry; React is lib/react.mjs,
//                         imported by the page as the module global R.
//   dist/react/index.html the same app.ts bundled for the JS engine, React on
//                         globalThis.R before app.ts evaluates.
// Usage: node build.mjs --perry <path-to-perry> [--backend web-legacy]
import { build } from "esbuild";
import { execFileSync } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const here = dirname(fileURLToPath(import.meta.url));
const { values } = parseArgs({
  options: {
    perry: { type: "string", default: process.env.PERRY_BIN ?? "perry" },
    backend: { type: "string", default: "web-legacy" },
  },
});

// TODO(web): `--target web` (the web-runtime page) needs a perry built with
// `--features target-wasi` and has no --web-module; add its build here when
// the matrix gains `backend: web`.
if (values.backend !== "web-legacy") {
  throw new Error(`backend ${values.backend} is not supported yet (only web-legacy)`);
}

const dist = join(here, "dist");
rmSync(dist, { recursive: true, force: true });
mkdirSync(join(dist, "perry", "lib"), { recursive: true });
mkdirSync(join(dist, "react"), { recursive: true });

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

await build({ ...common, entryPoints: [join(here, "src/react-entry.mjs")], outfile: join(dist, "perry/lib/react.mjs") });
await build({ ...common, entryPoints: [join(here, "src/twin-entry.mjs")], outfile: join(dist, "react/twin.js") });

// No inline script or style: the server's CSP forbids both.
writeFileSync(
  join(dist, "react/index.html"),
  '<!DOCTYPE html>\n<html><head><meta charset="utf-8"><title>island twin</title>' +
    '<script type="module" src="./twin.js"></script></head><body></body></html>\n',
);

execFileSync(
  values.perry,
  [
    "compile", join(here, "app.ts"),
    "--target", "web-legacy",
    "--web-layout", "split",
    "--web-module", "R=./lib/react.mjs",
    "-o", join(dist, "perry/app"),
  ],
  { stdio: "inherit" },
);
console.log("built dist/perry/app.html and dist/react/index.html");
