# Baseline: what one request costs on Perry and on Node, layer by layer

A measurement on public CI runners, run by a push to `doe/baseline-1231` (`.github/workflows/doe-baseline.yml`).
Only this branch has the workflow. All data is invented.

| Row | What runs |
|---|---|
| `http-fixed` | `node:http`, a constant answer |
| `http-json` | the same body made from the request: headers, URL, JSON |
| `http-web` | the same through `Request` and `Response`, as route handlers of Next use them |
| `next-api` | the small Next app in `next/`: a route handler with the same answer |
| `next-db` | the same plus one `SELECT 1` through `pg` |
| `next-page` | a page of 24 list items rendered on the server, about 10 kB |
| `react` | `renderToPipeableStream` of the same markup, no HTTP |
| `pg-*` | the package `pg` without HTTP against `postgres:17`, 10 connections |
| `wire-*` | only the decoding: `pg-protocol`'s parser and `pg`'s `Result` on recorded bytes |

**Compare a branch:** push the branch to this fork, put its name into `SECOND_REF` in the workflow, push. It is
measured against the commit of main it starts from. With `main` the same build runs as both arms, which shows the noise.
**Measure again without a build:** put the id of an earlier run into `REUSE_RUN`.

One program alone, for example row 9 in Node and in Perry:

```sh
cd doe/kit && npm ci
node pgwire.cjs 1000 600 200                    # 600 operations of 1,000 rows after 200 to warm up
perry compile pgwire.cjs -o pgwire && ./pgwire 1000 600 200
```

`CHECK=1` prints the decoded rows instead, to compare the two.

`measure.py` holds the counts and the phases, `analyze.py` writes the report, `groups.py` sorts functions into groups.
Programs are compiled with `--facts off` and without auto-optimize, because the whole-program analysis of the Next app
does not fit into the memory of a runner; all rows use the same setting.
