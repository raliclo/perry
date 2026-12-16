Two more places now treat a Node `Buffer` as the `Uint8Array` it is:

- `key in buffer` finds a key added to `Uint8Array.prototype` (`Uint8Array.prototype.zz = 1; "zz" in Buffer.alloc(8)` is `true`).
- `reverse()`, `sort()` and `sort(compare)` on a `Buffer` held in a `number[]`-typed binding reorder its bytes in place and return it. They used to throw a `TypeError`.

The open rows are listed in `docs/audits/2026-11-17-typed-array-kind-miss-audit.md`.
