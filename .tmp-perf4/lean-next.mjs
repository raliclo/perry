#!/usr/bin/env node
// lean-next.mjs <copy of .next/standalone>
// Leaves out Next.js code that a production server never runs, so that a compiler does not compile it.
// 移除 Next.js 正式伺服器永遠不會執行的程式碼，讓編譯器不必編譯它。只能用在 standalone 的「複本」上。
//
// 1. The development server: two files, reached only when the server is started with dev: true.
//    They become stubs that throw as soon as they are loaded.
// 2. The runtime selectors (module.compiled.js): reduced to the one runtime this build uses.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";

const fail = (text) => { console.error(`lean-next: ${text}`); process.exit(1); };
const root = resolve(process.argv[2] ?? fail("usage: lean-next.mjs <copy of .next/standalone>"));
const dist = join(root, "node_modules/next/dist");
if (!existsSync(join(root, "server.js")) || !existsSync(dist)) fail(`${root} is no standalone folder`);

// Files that file tracing left out would be found again in an outer node_modules.
for (let up = dirname(root); up !== dirname(up); up = dirname(up)) {
  if (existsSync(join(up, "node_modules/next"))) fail(`${up}/node_modules/next is above ${root}; copy the folder out of the project first`);
}
if (/\b(isDev|dev)\s*:\s*true\b/.test(readFileSync(join(root, "server.js"), "utf8"))) fail("server.js starts the development server");

// Which bundler built it, and which React channel its config needs: the rules of Next itself.
const manifest = findManifest();
const server = join(root, manifest.config.distDir, "server");
const turbopack = existsSync(join(server, "chunks/[turbopack]_runtime.js")) || existsSync(join(server, "chunks/ssr/[turbopack]_runtime.js"));
if (!turbopack && !existsSync(join(server, "webpack-runtime.js"))) fail(`no webpack or Turbopack runtime in ${server}`);
const { needsExperimentalReact } = createRequire(import.meta.url)(join(dist, "lib/needs-experimental-react.js"));
const experimental = needsExperimentalReact(manifest.config);

function findManifest() {
  const dir = /"distDir":"([^"]+)"/.exec(readFileSync(join(root, "server.js"), "utf8"))?.[1] ?? ".next";
  const file = join(root, dir, "required-server-files.json");
  if (!existsSync(file)) fail(`${file} is missing`);
  return JSON.parse(readFileSync(file, "utf8"));
}

const MARK = "/* lean-next */";
function replace(file, expected, text) {
  const path = join(dist, file);
  if (!existsSync(path)) return console.log(`  not there   ${file}`);
  const old = readFileSync(path, "utf8");
  // An unknown file is a new Next version: stop rather than guess.
  if (!old.startsWith(MARK) && !expected.test(old)) fail(`${file} does not look as expected; check this Next version`);
  writeFileSync(path, `${MARK} ${text}\n`);
  console.log(`  replaced    ${file}`);
}

const name = (k) => `${k}${turbopack ? "-turbo" : ""}${k === "app-page" && experimental ? "-experimental" : ""}.runtime.prod.js`;
console.log(`lean-next: ${turbopack ? "Turbopack" : "webpack"} build${experimental ? ", experimental React" : ""}`);
for (const [file, expected] of [
  ["server/lib/router-utils/setup-dev-bundler.js", /setupDevBundler/],
  ["server/dev/next-dev-server.js", /class DevServer/],
]) {
  const text = `next/dist/${file} is part of the development server, which was left out of this production build`;
  replace(file, expected, `"use strict"; throw Object.assign(new Error(${JSON.stringify(text)}), { code: "ERR_NEXT_DEV_LEFT_OUT" });`);
}
for (const kind of ["app-page", "pages"]) {
  if (!existsSync(join(dist, "compiled/next-server", name(kind)))) { console.log(`  no runtime  ${name(kind)}`); continue; }
  replace(`server/route-modules/${kind}/module.compiled.js`, /process\.env\.NEXT_RUNTIME === 'edge'[^]*process\.env\.TURBOPACK/,
    `"use strict"; module.exports = require("next/dist/compiled/next-server/${name(kind)}");`);
}
