# Island bench

A record-only speed test of a small React "island" compiled by Perry against
the same island run by the browser's JS engine. It never fails on speed: only
on a page error, a wrong result, lost cross-origin isolation, a spin-limit hit,
or (in CI) a build that cannot be told apart from its baseline.

## The app

`app.ts` is a weight x price calculator: two controlled inputs, an add button,
a keyed list with delete buttons, an effect that keeps `document.title` in
step with the total, and BigInt decimal math. No JSX.

| backend | Perry page | React twin |
|---|---|---|
| `web-legacy` | `app.ts`, `--target web-legacy --web-layout split --web-module R=./lib/react.mjs --minify`; React is `lib/react.mjs`, the module global `R` | `app.ts` bundled by esbuild, React on `globalThis.R` (`src/twin-entry.mjs`) |
| `web` | `app-web.ts`, `--target web`; React through ten `declare function` shims (`src/web-shim.mjs`, loaded before `perry-host.js`) | `app-web.ts` with the same shims, bundled by esbuild (`src/web-twin-entry.mjs`) |

The two backends run slightly different app sources. `--target web` cannot
read page objects or page globals, so `app-web.ts` keeps React's state tuples
on the page, keeps the line list in program state and builds children lists
through shims. Each backend is therefore compared with its own twin, and the
web/web-legacy ratio of the two twins shows how much the sources differ.
`--web-layout split` and `--web-module` exist only in integration builds; a
`web` page needs JSPI, which Chromium enables by default.

## Local use

```sh
npm ci
npx playwright install --only-shell chromium
# web-legacy only, one perry:
node build.mjs --perry /path/to/perry
# A/B against a baseline perry, both backends (web needs a target-wasi perry
# and its wasm32-wasip1 libperry_runtime.a directory):
node build.mjs --backends web-legacy,web --perry NEW --baseline OLD \
  --runtime-dir NEW_KIT --baseline-runtime-dir OLD_KIT
node bench.mjs --rows 5,50,200
```

`build.mjs` writes `dist/<backend>/<role>/` (role `new`, `old`, `react`) and
`dist/build.json`, which lists every page with its perry's `--version` and
sha256. `--web-perry` / `--web-baseline` override the binaries for the `web`
pages (default: `--perry` / `--baseline`); `--web-baseline=` builds the web
pages without a baseline.

`bench.mjs` options (defaults in brackets):

| option | meaning |
|---|---|
| `--rows 5,50,200` | list lengths; each gets its own fresh page load, seed and table |
| `--rounds 10` | rounds per list length; the page order rotates every round |
| `--batches 3` | batches of each step per page per round |
| `--batch 100` | interactions per batch; above 50 rows it scales by 50/rows (25 at 200 rows, at least 20) |
| `--warmup 2` | untimed warm-up batches of each step per page |
| `--loads 5` | interleaved page loads for time to first render |
| `--spin-passes 20` | untimed single interactions per step that count microtask spins |
| `--out`, `--label` | JSON result path, summary label |

## Method

- **Steps.** `weight` and `price` type a value into an input; `add/delete` is
  an add click followed by a delete of the oldest line, so the list stays at
  the seeded length. Each interaction waits, spinning on microtasks, until the
  DOM shows the result computed independently of the app.
- **Batch timing.** A batch is N interactions back to back, timed as one
  interval and divided by N (by 2N for add/delete, so it is ms per click).
  Under COOP/COEP the clock step is 5 us; a batch spans at least 100 ticks on
  every page (the summary prints the shortest batch in ticks and flags one
  under 100). The reported numbers are the batch median and the batch p95
  over all rounds.
- **Deferred work.** The page yields a macrotask between batches, outside the
  timed interval, so Perry's deferred handle sweep runs between batches. It is
  not counted in any step.
- **Spins.** Microtask spins per interaction are counted in separate untimed
  passes, one interaction at a time.
- **Interleaving.** All pages (both Perry builds and the twin, of every
  backend) are open in their own browser contexts. Each round runs every page
  once, in an order that rotates: new, old, react; then old, react, new; and
  so on. Every page runs the same interactions with the same values and row
  counts.
- **Correctness.** After each list length every page must hold the same total,
  the same line amounts (also checked against the driver's own model) and the
  same title. A mismatch fails the run.
- **Sizes.** Every file a page fetched during its loads, read from `dist/`,
  with raw, gzip -9 and brotli 11 sizes. The Perry legacy page total includes
  the `lib/react.mjs` it loads; the twin total is its HTML and bundle. The
  per-file breakdown is in a collapsed table.
- **Time to first render.** Navigation start to the insertion of `#weight`,
  over interleaved loads; median and minimum.

## The summary

Per list length and backend, one table:

| column | meaning |
|---|---|
| new / old / React ms (p95) | batch median (batch p95), ms per interaction |
| new/old | median ratio with % change; within +-3 % it reads "no change", unless every round's new/old ratio lies on the same side of 1.00 (chance 0.2 % at 10 rounds), then it is marked "every round" |
| new/React, old/React | median ratios against the twin |
| spins max | most microtask spins seen per interaction, per page |

Under each A/B table: the run-to-run spread of new/old, as min / IQR / max of
the per-round ratios (each round's batch median of new over that of old).
With both backends, a web/web-legacy table follows (Perry new, Perry old,
React twin). Then time to first render and page sizes. Without a baseline the
tables have one Perry column and a Perry/React ratio.

## CI: `.github/workflows/island-bench.yml`

Fork-only. It runs on `integ/**` pushes and on dispatch; a push to
`ci/island-bench` only registers the workflow.

| input | default | meaning |
|---|---|---|
| `perry_ref` | this commit | the perry under test ("new") |
| `baseline_ref` | see below | the perry to compare against ("old"), e.g. `integ/2026-12-19`; `none` measures one build |
| `rows` | `5,50,200` | list lengths |
| `rounds` | `10` | rounds per list length |

With `baseline_ref` empty and an `integ/*` name under test (the pushed branch,
or `perry_ref`), the `refs` job picks the newest `integ/*` branch that sorts
before it (`git ls-remote`). If there is none, or the name is not `integ/*`,
one build is measured and the summary says so. It never picks a non-integ ref.

Each job checks both refs out side by side and builds perry twice, each in its
own target dir with its own rust-cache key, so neither build restores or links
the other's artifacts. The build table in the summary records each ref,
commit, `--version` and binary sha256. The job fails if two different refs
are the same commit, or if two different commits produced the same binary.

| job | backends | perry build |
|---|---|---|
| macos-latest | web-legacy | `cargo build --release -p perry` per ref |
| windows-latest | web-legacy | same |
| ubuntu-latest | web-legacy, web | `--features target-wasi` per ref (it serves both backends), plus each ref's `wasm32-wasip1` runtime archive (`scripts/wasi_toolchain.sh`, `scripts/wasi_build_runtime.py`) |

`web` runs on Linux only: `scripts/wasi_toolchain.sh` is Unix-only, and the
upstream web-runtime browser job is Linux-only too. If the baseline does not
build with `target-wasi` or its runtime archive does not build, the web A/B is
skipped (web-legacy A/B kept) and the summary says so; if it does not build
at all, one build is measured.

**Runner minutes, roughly.** v1 (one build per job) took about 31 minutes
over the three jobs, almost all of it the perry build (6, 11 and 8 minutes on
Linux, Windows and macOS). The second build roughly doubles that with a cold
cache, the Linux job adds the `target-wasi` builds and two runtime archives,
and the benchmark itself takes a few minutes per job. Expect about 85-95
minutes in total with cold caches (macOS about 20, Windows about 28, Linux
about 40), less once the caches are warm.
