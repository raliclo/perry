# DOE: #14976 spread-reducer regression

The reducer `state = { ...state, [k]: v, last: k, count: state.count + 1 }` keeps
14 keys, yet each step on main costs more than the step before it.

## Cause

`structural` sends a default-prototype source with no spill and no overflow table to
`same_layout` (`crates/perry-runtime/src/object/spread.rs`). Since 33cda844a5
(#15849, "a spread copy's tail room is part of its layout bound"), `same_layout`
gives the copy the width `inline + tail` and publishes that width as the copy's
inline bound, where `inline` is the source's bound. The reducer's `tail` keys (`[k]`,
`last`, `count`) are keys that `state` already has, so the reserved room is never
filled. The next step starts from a source whose bound is 3 slots larger, and the
growth repeats:

- step *i* copies about `17 + 3i` slots, so *n* steps copy O(n^2) words in total;
- step *i* calls `publish_object_live_slot_count` with a bound that has not been seen
  before, so it mints a new layout per step;
- after 320,000 steps (the full benchmark) a single state object is about 960,000
  slots (7.7 MB) wide. The profile shows `spread_leading` and `munmap` at the top.

Control: one build with a runtime switch over the bound rule (levels below). Level
A0 (main's rule) reproduces the quadratic curve, and every other level on the same
binary removes it. A build of main from before 33cda844a5 (d6db794686) runs 32k steps
in 3 ms.

## Factors and levels

| factor | level | meaning |
|---|---|---|
| A: bound rule for a same-layout copy with `tail > 0` | A0 | bound = width = `inline + tail` (main) |
| | A1 | bound = `max(inline, count + tail)` (the source's keys plus the tail) |
| | A2 | no tail room: width = `inline`, no publish; later keys take the key-add/spill path |
| | A3 | width `inline + tail`, no publish (the rule before 33cda844a5) |
| B: physical width when A = A1 | B0 | width = bound |
| | B1 | width = `inline + tail` (wider than the bound) |
| C: where the work happens | runtime | `same_layout` in perry-runtime (every run below) |
| | codegen | not run: `tail` counts computed keys (`[k]`), so codegen cannot tell a new key from a repeated one |

Runs: A0, A1B0, A1B1, A2, A3 (one-factor-at-a-time around A1B0). One release
build ran all five through `PERRY_SPREAD_DOE` (a temporary switch, removed from
the committed fix). macOS arm64, Node 26.12.1. The machine was shared (load average
14-35), so each time is the minimum of 3 runs.

## Results

| config | 8k | 16k | 32k | peak RSS at 32k | new-key spread (1M ops) | full bench `spread_reduce` | `enumerate` | 32k output = Node | tail-room case (#15849) | `test_gap_spread_reduce_linear` |
|---|---:|---:|---:|---:|---:|---:|---:|---|---|---|
| A0 (main) | 79 ms | 404 ms | 1731 ms | 78 MB | 108 ms | 392,899 ms¹ | 91.2 ms¹ | yes | pass | **fail** (ratio 5.33) |
| **A1B0 (chosen)** | 1 ms | 1 ms | 3 ms | 14 MB | 105 ms | 39-52 ms | 40-46 ms | yes | pass | pass |
| A1B1 | 1 ms | 1 ms | 3 ms | 14 MB | 99 ms | 41-49 ms | 39-45 ms | yes | pass | pass |
| A2 | 2 ms | 3 ms | 7 ms | 15 MB | 124 ms | 85-100 ms | 40-46 ms | yes | pass | pass |
| A3 (pre-#15849) | 1 ms | 1 ms | 3 ms | 14 MB | 70 ms | 41-56 ms | 38-53 ms | yes | **fail** (reads `extra` as garbage) | pass |
| Node | 4 ms | 4 ms | 6 ms | | 22 ms | 50-55 ms | 6.5-7.1 ms | | | |

¹ From the issue run on the same machine (perry at 798bb356d5). A0 was not rerun for
the full bench because it takes about 400 s.

Full-bench peak RSS with A1B0: 21 MB (main: 94 MB). The benchmark's checksum
(`914712913`) matched Node's for every config.

Parity A/B on the same binary, `language/spread language/object
language/destructuring` (504 cases, macOS fast mode), A0 vs A1B0: the only change is
`language/spread/test_gap_spread_reduce_linear` going from parity_fail to pass. The
other non-passing cases (10 crash, 7 compile_fail, 6 parity_fail, among them
`test_gap_spread_call_iter_getter_once` and
`test_gap_spread_untyped_generator_member`) are the same under both levels and on a
plain main build. They are macOS-only results that the Linux snapshot does not list.

## Choice

**A1B0**: the copy reserves room for the source's own keys plus the literal's later
keys, and its width equals its bound.

- It is as fast as A3 and A1B1 on the reducer, with flat per-step cost and constant
  memory.
- It keeps #15849's invariant (every object of a layout word is as wide as its bound),
  so the tail-room case passes. A3 breaks that case.
- A1B1 also passes, but every object of its word is wider than the word's bound. That
  is the shape #15849 removed, and it wastes the extra slots.
- A2 spills new later keys instead of storing them inline. The reducer is 2x slower
  and the new-key spread 15% slower.

The new-key spread (`{ ...base, x, y }` with new keys) does not change between A0 and
A1B0. Under A1B0 the bound reaches the fixed point `count + tail` after one step,
so a chain mints at most one layout.

## Proof of the committed fix

- Unit test `object::spread_tests::spread_chain_over_its_own_keys_keeps_a_fixed_width`
  (64 steps of `{...s, tail 2}` over 4 keys):
  - with `spread.rs` reverted to the verification branch it fails, `the width grew
    along the chain: 132` (4 + 2 x 64);
  - with the fix it passes.
- `RUST_TEST_THREADS=1 cargo test --release -p perry-runtime` with the fix: 7255
  passed, 0 failed, 4 ignored. That includes `spread_tail_room_is_part_of_the_copy_layout_bound`,
  the #15849 unit test.
- Release build of the fix:
  - 8k/16k/32k steps take 1/3/5 ms, with peak RSS 15 MB at 32k.
  - `test_gap_spread_reduce_linear` passes.
  - The tail-room case's output matches Node.
  - The bench checksum matches Node.

## Remaining gap: enumerate

The `enumerate` phase does not depend on the spread fix: 38-46 ms at every level, on
the pre-regression build, and with the spread phase removed. It is a separate,
pre-existing constant-factor gap of about 6-7x against Node, which
`tests/parity/language/object/test_gap_for_in_cost_vs_object_keys.ts` pins (for-in is
about 2.3x a loop over `Object.keys` on Perry, and 0.3x on Node).

What dominates it is how the objects are built. Six keys are added to 2,000 objects,
and the table gives the cost of `for (const k in o)` over them, 200 rounds:

| construction | Perry | Node |
|---|---:|---:|
| `o = {kind}; o.id = ...` (static names) | 10.8 ms | 4.0 ms |
| `o = {kind}; o["id"] = ...` (constant computed) | 11.0 ms | 2.4 ms |
| `o = {}; for (n of names) o[n] = ...` | 11.7 ms | 2.7 ms |
| `o = {kind}; for (n of names) o[n] = ...` (the bench's shape) | 41.2 ms | 3.0 ms |
| `o = {kind}; o["f" + j] = ...` | 43.7 ms | 2.8 ms |

An add under a computed name gives the receiver an overflow table. When the receiver
already has layout keys (`{kind}`), the table copies them in as its first entries
(`overflow.rs`, the layout-to-table birth). The keyless inline slots past them
become hole entries. The birth also ORs `TABLE_KEY_HIDDEN`, because the copied prefix
is not decoded. Then:

- `keys_in_place_table` and `copy_table_keys_verbatim` refuse a `TABLE_KEY_HIDDEN`
  table, so `js_for_in_begin` takes the generic walk and allocates a snapshot per
  object (`for_in_keys_of_value` and `memset` in the profile).
- `for_in_loop_fact` matches the snapshot against the table's key column from the
  first string entry and stops at the first hole. Its fact covers only `kind`, so
  every later key's visit calls `js_for_in_key_live`, which falls back to the full
  `js_in_operator` (`in_operator_miss` plus a thread-local lookup). That is the top of
  the enumerate profile.

A `{}` that is built entirely by adds has no copied prefix: its table is a plain
append table, and for-in takes it in place (11.7 ms).

Possible fixes, not done here, because they reach into the FORINSNAP table design
(runtime and the codegen live check):

1. At the layout-to-table birth, set `TABLE_KEY_HIDDEN` only when the source record
   can hold a hidden name (its enum bits). Then let the in-place table path and the
   loop fact skip the keyless hole entries, through a masked table fact like the
   layout's `FACT_MASKED`.
2. Make `js_in_operator`'s fast path answer an own table key directly (a hash probe
   of the table), so the fallback visit costs a lookup instead of the miss path.
3. Give a dynamically extended layout object a layout transition rather than a table
   when the name is an interned atom (the static-name path is already 3.8x faster).

Even the fast paths are about 3-4x slower than Node's enum cache: one
`js_for_in_begin` call per object, and the live check per key.
