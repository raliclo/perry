// Record-only Perry-vs-React island speed test.
//
// Serves dist/ (see serve.mjs) and opens every page build.mjs made in headless
// Chromium, per backend (web-legacy, web): Perry "new" (the perry under test),
// Perry "old" (the baseline, when built) and that backend's React twin. The
// `web` page needs JSPI, which Chromium enables by default.
// For each list length in --rows it seeds the list,
// then times three steps inside each page: typing a weight, typing a price,
// and an add-then-delete pair (the list stays at the seeded length).
//
// Timing is by batch: N interactions back to back, each waiting until the DOM
// shows its expected result (spinning on microtasks), timed as one interval and
// divided by N. A batch spans at least 100 ticks of the 5 us cross-origin
// isolated clock, so no single interaction is read off a 1-2 tick timer. The
// page yields a macrotask between batches, outside the timed interval, so
// deferred work (Perry's handle sweep) runs between batches and is not counted.
// Microtask spins per interaction are counted in separate untimed passes.
//
// Rounds rotate the page order (new, old, react; old, react, new; ...), across
// every page of every backend. Every page runs the same interactions with the
// same values, so all pages must end each list length with the same total,
// line amounts and title.
// The run fails on a page error, a wrong result, lost cross-origin isolation
// or a spin limit hit -- never on speed.
//
// Usage: node bench.mjs [--rows 5,50,200] [--rounds 10] [--batches 3]
//                       [--batch 100] [--warmup 2] [--loads 5]
//                       [--spin-passes 20] [--out results/island-bench.json]
//                       [--label <text>]
import { chromium } from "playwright";
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { brotliCompressSync, constants as zc, gzipSync } from "node:zlib";
import { CSP, serve } from "./serve.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const { values: opt } = parseArgs({
  options: {
    rows: { type: "string", default: "5,50,200" },
    rounds: { type: "string", default: "10" },
    batches: { type: "string", default: "3" },
    batch: { type: "string", default: "100" },
    warmup: { type: "string", default: "2" },
    loads: { type: "string", default: "5" },
    "spin-passes": { type: "string", default: "20" },
    "spin-limit": { type: "string", default: "1000" },
    out: { type: "string", default: join(here, "results", "island-bench.json") },
    label: { type: "string", default: "" },
  },
});
const ROWS = opt.rows.split(",").map(Number);
const ROUNDS = Number(opt.rounds);
const BATCHES = Number(opt.batches);
const BATCH = Number(opt.batch);
const WARMUP = Number(opt.warmup);
const LOADS = Number(opt.loads);
const SPIN_PASSES = Number(opt["spin-passes"]);
const SPIN_LIMIT = Number(opt["spin-limit"]);
const STEPS = ["weight", "price", "adddel"];
const STEP_NAME = { weight: "weight", price: "price", adddel: "add/delete (per click)" };
const TICK_MS = 0.005;
// Above 50 rows a Perry interaction takes milliseconds; a smaller batch still
// spans far more than 100 ticks on every page and keeps CI time down.
const batchFor = (rows) => (rows > 50 ? Math.max(20, Math.round((BATCH * 50) / rows)) : BATCH);

const dist = join(here, "dist");
const build = JSON.parse(readFileSync(join(dist, "build.json"), "utf8"));
const BACKENDS = build.backends;
const PAGES = Object.fromEntries(build.pages.map((p) => [p.id, p.path]));
const NAMES = Object.keys(PAGES);
const ab = (backend) => NAMES.includes(`${backend}/old`);

// ---- the in-page driver (runs inside the page; must be self-contained) ----
function installDriver({ spinLimit }) {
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
  const WEIGHTS = ["1.250", "0.5", "2.125", "3", "0.875", "12.5"];
  const PRICES = ["12.50", "3.99", "100", "0.75", "7.2", "1.05"];
  // The counters persist across batches, so consecutive values always differ
  // and every interaction changes the DOM.
  let wi = 0;
  let pi = 0;
  const model = []; // expected line amounts (cents), oldest first
  async function until(cond, what) {
    let spins = 0;
    while (!cond()) {
      if (++spins > spinLimit) throw new Error(`spin limit ${spinLimit} hit waiting for ${what}`);
      await Promise.resolve();
    }
    return spins;
  }
  const input = (el, text) => {
    setter.call(el, text);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  };
  const amountEl = $("#line-amount");
  const list = $("#lines");
  const totalEl = $("#total");
  const addBtn = $("#add");

  async function typeBatch(sel, values, seq, n, other, step, rec) {
    const el = $(sel);
    const vals = [];
    const want = [];
    for (let i = 0; i < n; i++) {
      const v = values[seq++ % values.length];
      vals.push(v);
      want.push(fmt(step === "weight" ? cents(v, other) : cents(other, v)));
    }
    const t0 = performance.now();
    for (let i = 0; i < n; i++) {
      input(el, vals[i]);
      const s = await until(() => amountEl.textContent === want[i] && el.value === vals[i], step);
      if (rec) rec.push(s);
    }
    return { ms: performance.now() - t0, seq };
  }
  async function weight(n, rec) {
    const r = await typeBatch("#weight", WEIGHTS, wi, n, $("#price").value, "weight", rec);
    wi = r.seq;
    return r.ms;
  }
  async function price(n, rec) {
    const r = await typeBatch("#price", PRICES, pi, n, $("#weight").value, "price", rec);
    pi = r.seq;
    return r.ms;
  }
  async function adddel(n, rec) {
    const amount = cents($("#weight").value, $("#price").value);
    if (amount <= 0n || addBtn.disabled) throw new Error(`add disabled for amount ${fmt(amount)}`);
    const base = model.length;
    let sum = model.reduce((a, b) => a + b, 0n);
    const afterAdd = [];
    const afterDelete = [];
    for (let i = 0; i < n; i++) {
      model.push(amount);
      sum += amount;
      afterAdd.push(fmt(sum));
      sum -= model.shift();
      afterDelete.push(fmt(sum));
    }
    const t0 = performance.now();
    for (let i = 0; i < n; i++) {
      addBtn.click();
      const s1 = await until(() => list.children.length === base + 1 && totalEl.textContent === afterAdd[i], "add");
      const first = list.firstElementChild;
      first.querySelector("button.delete").click();
      const s2 = await until(
        () => list.children.length === base && totalEl.textContent === afterDelete[i] && !first.isConnected,
        "delete",
      );
      if (rec) rec.push(s1, s2);
    }
    return performance.now() - t0;
  }
  const run = { weight, price, adddel };
  const yieldTask = () => new Promise((ok) => setTimeout(ok, 5));

  self.__bench = {
    async seed(rows) {
      input($("#weight"), "1");
      await until(() => amountEl.textContent === "0.00", "seed weight");
      input($("#price"), "1.00");
      await until(() => amountEl.textContent === "1.00", "seed price");
      while (model.length < rows) {
        addBtn.click();
        model.push(100n);
        await until(() => list.children.length === model.length, "seed add");
      }
    },
    // `batches` batches of each step, n interactions each; ms per batch.
    async round(batches, n) {
      const out = { weight: [], price: [], adddel: [] };
      for (let b = 0; b < batches; b++) {
        for (const step of Object.keys(run)) {
          out[step].push(await run[step](n, null));
          await yieldTask();
        }
      }
      return out;
    },
    // Untimed: one interaction at a time, recording microtask spins.
    async spins(passes) {
      const out = { weight: [], price: [], adddel: [] };
      for (let i = 0; i < passes; i++) {
        for (const step of Object.keys(run)) await run[step](1, out[step]);
      }
      await yieldTask();
      return out;
    },
    async final() {
      // The effect keeps document.title in step with the total.
      await until(() => document.title === `Total ${totalEl.textContent}`, "document.title");
      const lineAmounts = [...list.children].map((li) => li.querySelector(".amount").textContent);
      const want = model.map(fmt);
      if (JSON.stringify(lineAmounts) !== JSON.stringify(want)) {
        throw new Error(`line amounts ${JSON.stringify(lineAmounts)} != expected ${JSON.stringify(want)}`);
      }
      return { total: totalEl.textContent, lineAmounts, title: document.title };
    },
  };
}

// ---- stats ---------------------------------------------------------------
const sorted = (xs) => [...xs].sort((a, b) => a - b);
const quantile = (xs, q) => {
  const s = sorted(xs);
  return s[Math.min(s.length - 1, Math.floor(q * s.length))];
};
const median = (xs) => {
  const s = sorted(xs);
  const m = s.length >> 1;
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2;
};
const mean = (xs) => xs.reduce((a, b) => a + b, 0) / xs.length;
const stat = (xs) => ({ n: xs.length, median: median(xs), p95: quantile(xs, 0.95), mean: mean(xs), min: Math.min(...xs), max: Math.max(...xs) });

// ---- sizes: every file a page fetched, read from dist/ ---------------------
function sizeOf(rel) {
  const buf = readFileSync(join(dist, rel));
  return {
    file: rel,
    raw: buf.length,
    gzip: gzipSync(buf, { level: 9 }).length,
    brotli: brotliCompressSync(buf, { params: { [zc.BROTLI_PARAM_QUALITY]: 11 } }).length,
  };
}

// ---- main ----------------------------------------------------------------
const server = await serve(dist);
const origin = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true });
const errors = [];
const fetched = Object.fromEntries(NAMES.map((n) => [n, new Set()]));
const result = {
  label: opt.label,
  date: new Date().toISOString(),
  platform: `${process.platform}-${process.arch}`,
  node: process.version,
  browser: `chromium ${browser.version()}`,
  csp: CSP,
  build,
  config: { rows: ROWS, rounds: ROUNDS, batches: BATCHES, batch: BATCH, warmup: WARMUP, loads: LOADS, spinPasses: SPIN_PASSES, spinLimit: SPIN_LIMIT },
  rows: {},
};

async function open(name) {
  const context = await browser.newContext();
  const page = await context.newPage();
  page.on("pageerror", (e) => errors.push(`${name}: pageerror: ${e.message}`));
  page.on("console", (m) => { if (m.type() === "error") errors.push(`${name}: console.error: ${m.text()}`); });
  page.on("response", (r) => {
    const u = new URL(r.url());
    if (u.origin === origin && r.status() === 200) fetched[name].add(decodeURIComponent(u.pathname).slice(1));
  });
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
const failIfErrors = () => { if (errors.length) throw new Error(errors.join("\n")); };

try {
  const pages = {};
  for (const name of NAMES) pages[name] = await open(name);
  const ttfr = Object.fromEntries(NAMES.map((n) => [n, []]));
  for (let i = 0; i < LOADS; i++) {
    for (const name of NAMES) ttfr[name].push((await load(pages[name], name)).ttfr);
  }
  result.crossOriginIsolated = true;
  result.ttfr_ms = Object.fromEntries(NAMES.map((n) => [n, stat(ttfr[n])]));
  result.sizes = {};
  for (const name of NAMES) {
    const files = [...fetched[name]].sort().map(sizeOf);
    const total = (k) => files.reduce((a, f) => a + f[k], 0);
    result.sizes[name] = { files, raw: total("raw"), gzip: total("gzip"), brotli: total("brotli") };
  }

  for (const rows of ROWS) {
    const n = batchFor(rows);
    for (const name of NAMES) {
      await load(pages[name], name);
      await pages[name].bringToFront();
      await pages[name].evaluate(installDriver, { spinLimit: SPIN_LIMIT });
      await pages[name].evaluate((r) => self.__bench.seed(r), rows);
      for (let w = 0; w < WARMUP; w++) await pages[name].evaluate(([b, k]) => self.__bench.round(b, k), [1, n]);
    }
    failIfErrors();
    // batch ms, per page and step, grouped by round
    const perRound = Object.fromEntries(NAMES.map((p) => [p, Object.fromEntries(STEPS.map((s) => [s, []]))]));
    for (let r = 0; r < ROUNDS; r++) {
      const k = r % NAMES.length;
      for (const name of [...NAMES.slice(k), ...NAMES.slice(0, k)]) {
        await pages[name].bringToFront();
        const out = await pages[name].evaluate(([b, m]) => self.__bench.round(b, m), [BATCHES, n]);
        for (const s of STEPS) perRound[name][s].push(out[s]);
      }
      console.log(`rows ${rows}: round ${r + 1}/${ROUNDS} done`);
    }
    const spins = {};
    const finals = {};
    for (const name of NAMES) {
      await pages[name].bringToFront();
      const sp = await pages[name].evaluate((p) => self.__bench.spins(p), SPIN_PASSES);
      spins[name] = Object.fromEntries(STEPS.map((s) => [s, { max: Math.max(...sp[s]), mean: mean(sp[s]) }]));
      finals[name] = await pages[name].evaluate(() => self.__bench.final());
    }
    failIfErrors();
    const [first, ...rest] = NAMES;
    for (const name of rest) {
      if (JSON.stringify(finals[name]) !== JSON.stringify(finals[first])) {
        throw new Error(`rows ${rows}: pages disagree: ${first} ${JSON.stringify(finals[first])} ${name} ${JSON.stringify(finals[name])}`);
      }
    }

    const perClick = (s) => (s === "adddel" ? 2 * n : n);
    const steps = {};
    let minTicks = Infinity;
    for (const s of STEPS) {
      const x = { spins: {} };
      for (const name of NAMES) {
        const batches = perRound[name][s].flat();
        minTicks = Math.min(minTicks, Math.min(...batches) / TICK_MS);
        x[name] = stat(batches.map((ms) => ms / perClick(s)));
        x.spins[name] = spins[name][s];
      }
      const ratio = (a, b) => x[a].median / x[b].median;
      x.ratios = {};
      for (const be of BACKENDS) {
        const r = (x.ratios[be] = { new_react: ratio(`${be}/new`, `${be}/react`) });
        if (ab(be)) {
          r.old_react = ratio(`${be}/old`, `${be}/react`);
          r.new_old = ratio(`${be}/new`, `${be}/old`);
          // Run-to-run spread: the new/old ratio of each round's batch medians.
          const rr = perRound[`${be}/new`][s].map((b, i) => median(b) / median(perRound[`${be}/old`][s][i]));
          r.new_old_rounds = { min: Math.min(...rr), q25: quantile(rr, 0.25), median: median(rr), q75: quantile(rr, 0.75), max: Math.max(...rr) };
        }
      }
      if (BACKENDS.length === 2) {
        x.ratios.web_vs_legacy = { new: ratio("web/new", "web-legacy/new"), react: ratio("web/react", "web-legacy/react") };
        if (ab("web") && ab("web-legacy")) x.ratios.web_vs_legacy.old = ratio("web/old", "web-legacy/old");
      }
      steps[s] = x;
    }
    result.rows[rows] = { batch: n, minBatchTicks: Math.floor(minTicks), steps, finals: finals[first] };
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
const pct = (r) => `${r >= 1 ? "+" : ""}${((r - 1) * 100).toFixed(1)}%`;
// Within +-3 % the change shows as "no change", unless every round's ratio
// lies on the same side of 1.00 (by chance: 2 in 2^rounds, 0.2 % at 10).
function newOld(r, q) {
  if (Math.abs(r - 1) > 0.03) return `${r.toFixed(3)} (${pct(r)})`;
  if (q.min > 1 || q.max < 1) return `${r.toFixed(3)} (${pct(r)}, every round)`;
  return `no change (${pct(r)})`;
}
const cell = (s) => `${f3(s.median)} (${f3(s.p95)})`;
const ROLE = (be) => ({ new: ab(be) ? "new" : "Perry", old: "old", react: "React" });
const roles = (be) => NAMES.filter((n) => n.startsWith(`${be}/`)).map((n) => n.slice(be.length + 1));
const pageName = (id) => {
  const [be, role] = [id.slice(0, id.lastIndexOf("/")), id.slice(id.lastIndexOf("/") + 1)];
  return `${be} ${ROLE(be)[role]}`;
};

let md = `### Island bench ${result.label ? `(${result.label}) ` : ""}— ${result.platform}, ${result.browser}\n\n`;
for (const p of build.pages) if (p.perry) md += `- ${pageName(p.id)}: \`${p.perry.version}\`, perry sha256 \`${p.perry.sha256.slice(0, 12)}\`\n`;
md += `\ncrossOriginIsolated: ${result.crossOriginIsolated}. Per list length: ${ROUNDS} rounds in rotating page order, ${BATCHES} batches of each step per page per round, after ${WARMUP} warm-up batches. Cells are batch median (batch p95) in ms per interaction.\n`;
if (BACKENDS.length === 2) md += "The backends run slightly different app sources: `web` (app-web.ts) reaches React through declare-function shims and keeps the list in program state, because it cannot read page objects or page globals yet. Each backend is compared with its own twin.\n";
for (const rows of ROWS) {
  const R = result.rows[rows];
  md += `\n#### ${rows} rows (batch of ${R.batch}; shortest batch ${R.minBatchTicks} ticks${R.minBatchTicks < 100 ? ", under 100: coarse" : ""}; all pages end at total ${R.finals.total})\n`;
  for (const be of BACKENDS) {
    const rs = roles(be);
    const A = ab(be);
    md += `\n${be}:\n\n| step | ${rs.map((r) => `${ROLE(be)[r]} ms (p95)`).join(" | ")} | ${A ? "new/old | new/React | old/React" : "Perry/React"} | spins max |\n`;
    md += `|---|${rs.map(() => "---:|").join("")}${A ? "---:|---:|---:|" : "---:|"}---:|\n`;
    for (const s of STEPS) {
      const x = R.steps[s];
      const q = x.ratios[be];
      const ratios = A
        ? `${newOld(q.new_old, q.new_old_rounds)} | ${q.new_react.toFixed(2)}x | ${q.old_react.toFixed(2)}x`
        : `${q.new_react.toFixed(2)}x`;
      md += `| ${STEP_NAME[s]} | ${rs.map((r) => cell(x[`${be}/${r}`])).join(" | ")} | ${ratios} | ${rs.map((r) => x.spins[`${be}/${r}`].max).join("/")} |\n`;
    }
    if (A) {
      md += `\nRun-to-run spread of ${be} new/old (per-round ratio, min / IQR / max): `;
      md += STEPS.map((s) => {
        const q = R.steps[s].ratios[be].new_old_rounds;
        return `${STEP_NAME[s]} ${q.min.toFixed(3)} / ${q.q25.toFixed(3)}–${q.q75.toFixed(3)} / ${q.max.toFixed(3)}`;
      }).join("; ") + ".\n";
    }
  }
  if (BACKENDS.length === 2) {
    const hasOld = R.steps.weight.ratios.web_vs_legacy.old !== undefined;
    md += `\nweb / web-legacy (batch medians; the twins' ratio shows how far the app sources differ):\n\n| step | Perry new | ${hasOld ? "Perry old | " : ""}React twin |\n|---|---:|${hasOld ? "---:|" : ""}---:|\n`;
    for (const s of STEPS) {
      const w = R.steps[s].ratios.web_vs_legacy;
      md += `| ${STEP_NAME[s]} | ${w.new.toFixed(2)}x | ${hasOld ? `${w.old.toFixed(2)}x | ` : ""}${w.react.toFixed(2)}x |\n`;
    }
  }
}
md += `\nTime to first render (${LOADS} interleaved loads, median / min): ${NAMES.map((n) => `${pageName(n)} ${result.ttfr_ms[n].median.toFixed(1)} / ${result.ttfr_ms[n].min.toFixed(1)} ms`).join(", ")}.\n\n`;
md += "Page totals (every file the page fetched):\n\n| page | files | raw KiB | gzip -9 KiB | brotli 11 KiB |\n|---|---:|---:|---:|---:|\n";
for (const n of NAMES) {
  const z = result.sizes[n];
  md += `| ${pageName(n)} | ${z.files.length} | ${kb(z.raw)} | ${kb(z.gzip)} | ${kb(z.brotli)} |\n`;
}
md += "\n<details><summary>Per file</summary>\n\n| page | file | raw KiB | gzip KiB | brotli KiB |\n|---|---|---:|---:|---:|\n";
for (const n of NAMES) {
  for (const f of result.sizes[n].files) md += `| ${pageName(n)} | ${f.file} | ${kb(f.raw)} | ${kb(f.gzip)} | ${kb(f.brotli)} |\n`;
}
md += "\n</details>\n";
console.log("\n" + md);
if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, md + "\n");
console.log(`wrote ${opt.out}`);
