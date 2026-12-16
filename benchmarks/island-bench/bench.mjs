// Record-only Perry-vs-React island speed test.
//
// Serves dist/ (see serve.mjs), opens the Perry page and the React twin in
// headless Chromium, and times four steps inside each page: typing a weight,
// typing a price, adding a line, deleting a line. Each step is timed from the
// dispatch of its event until the DOM shows the expected result, by spinning
// on microtasks; the spin count is recorded per step. Rounds alternate Perry
// and React. The run fails on a page error, a wrong result, a lost cross-origin
// isolation or a spin limit hit -- never on speed.
//
// Usage: node bench.mjs [--rounds 6] [--iters 300] [--warmup 100] [--loads 5]
//                       [--out results/island-bench.json] [--label <text>]
import { chromium } from "playwright";
import { appendFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { gzipSync } from "node:zlib";
import { CSP, serve } from "./serve.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const { values: opt } = parseArgs({
  options: {
    rounds: { type: "string", default: "6" },
    iters: { type: "string", default: "300" },
    warmup: { type: "string", default: "100" },
    loads: { type: "string", default: "5" },
    "spin-limit": { type: "string", default: "1000" },
    out: { type: "string", default: join(here, "results", "island-bench.json") },
    label: { type: "string", default: "" },
  },
});
const ROUNDS = Number(opt.rounds);
const ITERS = Number(opt.iters);
const WARMUP = Number(opt.warmup);
const LOADS = Number(opt.loads);
const SPIN_LIMIT = Number(opt["spin-limit"]);
const STEPS = ["weight", "price", "add", "delete"];
const SEED_LINES = 5;
const PAGES = { perry: "/perry/app.html", react: "/react/index.html" };

// ---- sizes ---------------------------------------------------------------
const dist = join(here, "dist");
function sizeOf(path) {
  const buf = readFileSync(path);
  return { file: path.slice(dist.length + 1), raw: buf.length, gzip: gzipSync(buf, { level: 9 }).length };
}
function pick(dir, re) {
  const hit = readdirSync(join(dist, dir)).filter((f) => re.test(f));
  if (hit.length !== 1) throw new Error(`expected one ${re} in dist/${dir}, found ${hit.length}`);
  return join(dist, dir, hit[0]);
}
const sizes = {
  wasm: sizeOf(pick("perry", /^app\..*\.wasm$/)),
  runtime_js: sizeOf(pick("perry", /^perry-runtime\..*\.js$/)),
  runtime_css: sizeOf(pick("perry", /^perry-runtime\..*\.css$/)),
  app_js: sizeOf(pick("perry", /^app\..*\.js$/)),
  react_bundle: sizeOf(join(dist, "perry/lib/react.mjs")),
  twin_bundle: sizeOf(join(dist, "react/twin.js")),
};

// ---- the in-page driver (runs inside the page; must be self-contained) ----
async function driveRound({ iters, spinLimit, seed, record }) {
  if (!self.crossOriginIsolated) throw new Error("page is not crossOriginIsolated");
  const $ = (sel) => document.querySelector(sel);
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
  // Independent of app.ts: the expected cents for weight (3 dp) x price (2 dp).
  const scaled = (s, k) => {
    const [w, f = ""] = s.split(".");
    return BigInt((w || "0") + f.padEnd(k, "0"));
  };
  const cents = (w, p) => (scaled(w, 3) * scaled(p, 2) + 500n) / 1000n;
  const fmt = (c) => `${c / 100n}.${String(c % 100n).padStart(2, "0")}`;
  const lines = () => document.querySelectorAll("#lines > li");
  const sumLines = () => {
    let t = 0n;
    for (const li of lines()) t += scaled(li.querySelector(".amount").textContent, 2);
    return t;
  };
  async function until(cond, what) {
    let spins = 0;
    while (!cond()) {
      if (++spins > spinLimit) throw new Error(`spin limit ${spinLimit} hit waiting for ${what}`);
      await Promise.resolve();
    }
    return spins;
  }
  const weights = ["1.250", "0.5", "2.125", "3", "0.875", "12.5"];
  const prices = ["12.50", "3.99", "100", "0.75", "7.2", "1.05"];
  const samples = { weight: [], price: [], add: [], delete: [] };
  const spins = { weight: [], price: [], add: [], delete: [] };
  const type = async (sel, text, expectAmount, step) => {
    const el = $(sel);
    const t0 = performance.now();
    setter.call(el, text);
    el.dispatchEvent(new Event("input", { bubbles: true }));
    const n = await until(() => $("#line-amount").textContent === expectAmount && el.value === text, step);
    const dt = performance.now() - t0;
    if (record) { samples[step].push(dt); spins[step].push(n); }
  };

  // Seed the list so add/delete reconcile a keyed list of SEED+1 items.
  while (lines().length < seed) {
    await type("#weight", "1", fmt(cents("1", $("#price").value || "0")), "weight");
    await type("#price", "1.00", fmt(cents("1", "1.00")), "price");
    const want = lines().length + 1;
    $("#add").click();
    await until(() => lines().length === want, "seed add");
  }
  for (const k in samples) { samples[k].length = 0; spins[k].length = 0; }

  for (let i = 0; i < iters; i++) {
    const w = weights[i % weights.length];
    const p = prices[(i * 5 + 1) % prices.length];
    const amount = cents(w, p);
    // A distinct pair each time so every step changes the DOM.
    await type("#weight", w, fmt(cents(w, $("#price").value || "0")), "weight");
    await type("#price", p, fmt(amount), "price");
    if ($("#add").disabled) throw new Error(`add disabled for amount ${fmt(amount)}`);

    const before = lines().length;
    const totalAfterAdd = fmt(sumLines() + amount);
    let t0 = performance.now();
    $("#add").click();
    let n = await until(() => lines().length === before + 1 && $("#total").textContent === totalAfterAdd, "add");
    let dt = performance.now() - t0;
    if (record) { samples.add.push(dt); spins.add.push(n); }

    const first = lines()[0];
    const firstId = first.id;
    const totalAfterDelete = fmt(sumLines() - scaled(first.querySelector(".amount").textContent, 2));
    t0 = performance.now();
    first.querySelector("button.delete").click();
    n = await until(
      () => lines().length === before && $("#total").textContent === totalAfterDelete && !document.getElementById(firstId),
      "delete",
    );
    dt = performance.now() - t0;
    if (record) { samples.delete.push(dt); spins.delete.push(n); }
  }
  // Function check: the effect keeps document.title in step with the total.
  await until(() => document.title === `Total ${$("#total").textContent}`, "document.title");
  return {
    samples,
    spins,
    total: $("#total").textContent,
    lineAmounts: [...lines()].map((li) => li.querySelector(".amount").textContent),
    title: document.title,
  };
}

// ---- stats ---------------------------------------------------------------
const quantile = (xs, q) => {
  const s = [...xs].sort((a, b) => a - b);
  return s[Math.min(s.length - 1, Math.floor(q * s.length))];
};
const median = (xs) => {
  const s = [...xs].sort((a, b) => a - b);
  const m = s.length >> 1;
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2;
};
const mean = (xs) => xs.reduce((a, b) => a + b, 0) / xs.length;
const stat = (xs) => ({ n: xs.length, median: median(xs), p95: quantile(xs, 0.95), mean: mean(xs), min: Math.min(...xs), max: Math.max(...xs) });

// ---- main ----------------------------------------------------------------
const server = await serve(dist);
const origin = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true });
const errors = [];
const result = {
  label: opt.label,
  date: new Date().toISOString(),
  platform: `${process.platform}-${process.arch}`,
  node: process.version,
  browser: `chromium ${browser.version()}`,
  csp: CSP,
  config: { rounds: ROUNDS, iters: ITERS, warmup: WARMUP, loads: LOADS, spinLimit: SPIN_LIMIT, seedLines: SEED_LINES },
  sizes,
};

async function open(name) {
  const context = await browser.newContext();
  const page = await context.newPage();
  page.on("pageerror", (e) => errors.push(`${name}: pageerror: ${e.message}`));
  page.on("console", (m) => { if (m.type() === "error") errors.push(`${name}: console.error: ${m.text()}`); });
  // Time to first render: navigation start (performance time origin) until #weight exists.
  await page.addInitScript(() => {
    const seen = () => {
      if (!self.__ttfr && document.getElementById("weight")) { self.__ttfr = performance.now(); return true; }
      return false;
    };
    new MutationObserver((_, obs) => { if (seen()) obs.disconnect(); })
      .observe(document, { childList: true, subtree: true });
  });
  return page;
}
async function load(page, name) {
  await page.goto(origin + PAGES[name], { waitUntil: "load" });
  await page.waitForSelector("#weight", { timeout: 30000 });
  const info = await page.evaluate(() => ({ coi: self.crossOriginIsolated, ttfr: self.__ttfr }));
  if (info.coi !== true) throw new Error(`${name}: crossOriginIsolated is ${info.coi}`);
  return info;
}

try {
  const pages = { perry: await open("perry"), react: await open("react") };
  const ttfr = { perry: [], react: [] };
  for (let i = 0; i < LOADS; i++) {
    for (const name of ["perry", "react"]) ttfr[name].push((await load(pages[name], name)).ttfr);
  }
  result.crossOriginIsolated = true;

  const samples = { perry: {}, react: {} };
  const spins = { perry: {}, react: {} };
  const finals = {};
  for (const name of ["perry", "react"]) {
    for (const s of STEPS) { samples[name][s] = []; spins[name][s] = []; }
    await pages[name].bringToFront();
    await pages[name].evaluate(driveRound, { iters: WARMUP, spinLimit: SPIN_LIMIT, seed: SEED_LINES, record: false });
  }
  for (let r = 0; r < ROUNDS; r++) {
    const order = r % 2 === 0 ? ["perry", "react"] : ["react", "perry"];
    for (const name of order) {
      await pages[name].bringToFront();
      const out = await pages[name].evaluate(driveRound, { iters: ITERS, spinLimit: SPIN_LIMIT, seed: SEED_LINES, record: true });
      for (const s of STEPS) { samples[name][s].push(...out.samples[s]); spins[name][s].push(...out.spins[s]); }
      finals[name] = { total: out.total, lineAmounts: out.lineAmounts, title: out.title };
    }
    console.log(`round ${r + 1}/${ROUNDS} done`);
  }
  if (errors.length) throw new Error(errors.join("\n"));
  if (JSON.stringify(finals.perry) !== JSON.stringify(finals.react)) {
    throw new Error(`pages disagree: perry ${JSON.stringify(finals.perry)} react ${JSON.stringify(finals.react)}`);
  }
  result.finals = finals;
  result.ttfr_ms = { perry: stat(ttfr.perry), react: stat(ttfr.react) };
  result.steps = {};
  for (const s of STEPS) {
    const p = stat(samples.perry[s]);
    const q = stat(samples.react[s]);
    result.steps[s] = {
      perry_ms: p,
      react_ms: q,
      ratio_median: p.median / q.median,
      ratio_mean: p.mean / q.mean,
      spins: { perry: stat(spins.perry[s]), react: stat(spins.react[s]) },
    };
  }
} finally {
  await browser.close();
  server.close();
}

// ---- output --------------------------------------------------------------
mkdirSync(dirname(opt.out), { recursive: true });
writeFileSync(opt.out, JSON.stringify(result, null, 2) + "\n");

const f3 = (x) => x.toFixed(3);
const kb = (b) => (b / 1024).toFixed(1);
let md = `### Island bench ${result.label ? `(${result.label}) ` : ""}— ${result.platform}, ${result.browser}\n\n`;
md += `crossOriginIsolated: ${result.crossOriginIsolated}; ${ROUNDS} alternating rounds x ${ITERS} iterations after ${WARMUP} warm-up; both pages end at total ${result.finals.perry.total}.\n\n`;
md += "| step | Perry median ms | React median ms | Perry/React (median) | Perry p95 | React p95 | Perry mean | React mean | spins max P/R |\n";
md += "|---|---:|---:|---:|---:|---:|---:|---:|---:|\n";
for (const s of STEPS) {
  const x = result.steps[s];
  md += `| ${s} | ${f3(x.perry_ms.median)} | ${f3(x.react_ms.median)} | ${x.ratio_median.toFixed(2)}x | ${f3(x.perry_ms.p95)} | ${f3(x.react_ms.p95)} | ${f3(x.perry_ms.mean)} | ${f3(x.react_ms.mean)} | ${x.spins.perry.max}/${x.spins.react.max} |\n`;
}
md += `\nTime to first render (median of ${LOADS}): Perry ${result.ttfr_ms.perry.median.toFixed(1)} ms, React ${result.ttfr_ms.react.median.toFixed(1)} ms.\n\n`;
md += "| file | raw KiB | gzip KiB |\n|---|---:|---:|\n";
for (const [k, v] of Object.entries(sizes)) md += `| ${k} (${v.file}) | ${kb(v.raw)} | ${kb(v.gzip)} |\n`;
console.log("\n" + md);
if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, md + "\n");
console.log(`wrote ${opt.out}`);
