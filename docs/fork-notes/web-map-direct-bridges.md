# Fork note: direct Map bridges on the legacy web target

Branch `perf/web-map-direct-bridges`. These measurements were never posted
upstream; they are kept here as reference.

## Why

On `main`, a `const m = new Map()` binding is typed `Any`, so `m.get`,
`m.set` and `m.has` always took the generic method path and never reached
the `map_*` bridges. PR #16001 (closed 2026-12-14, legacy backend) made that
generic path one bridge longer.

## What this branch does

It lowers Map `get`/`set`/`has`/`delete`/`size` on `new Map(...)` const
bindings to a single direct bridge. The bridge returns its exception flag, so
no separate `has_exception` call is needed. Subclass overrides, patched
prototypes and non-Map receivers still take the generic path.

## Measurements

| bench (2M) | main | + direct Map bridge | + #16001 + direct Map bridge |
|---|---|---|---|
| Map<number,number> set/has/get | 1456 ms [14] | 863 ms [9] | 860 ms [9] |
| Map<string,number> set/has/get | 1656 ms [16] | 1059 ms [11] | 1061 ms [11] |
| Map<object,number> set/has/get | 1847 ms [16] | 1201 ms [11] | 1191 ms [11] |

Method: Chrome 158 headless over CDP, median of 3 page loads, variants
interleaved. `[n]` = bridge calls per iteration. Checksums identical.
Measured 2026-12-13 against #16001 head 0f73a53194.

## Scope

Legacy `--target web` only; upstream is replacing it with
`--target web-runtime`.
