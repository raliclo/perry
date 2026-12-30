// `arguments` objects: dayjs `cfg.args = arguments` (escapes), validator/lodash `arguments.length` / `arguments[i]` reads.
"use strict";
const variant = process.argv[2]; const N = Number(process.argv[3]);
const keep = new Array(1024);
function makeArgs(date, c) { const cfg = typeof c === "object" ? c : {}; cfg.date = date; cfg.args = arguments; return cfg; }
function makeRest(...a) { const cfg = typeof a[1] === "object" ? a[1] : {}; cfg.date = a[0]; cfg.args = a; return cfg; }
function mergeArgs() { const obj = arguments.length > 0 && arguments[0] !== undefined ? arguments[0] : {}; const d = arguments.length > 1 ? arguments[1] : undefined; return d ? obj : obj; }
function mergeNamed(a, b) { const obj = a !== undefined ? a : {}; return b ? obj : obj; }
function run(n) {
  let s = 0;
  if (variant === "escape_arguments") for (let i = 0; i < n; i++) { const o = makeArgs(i, { k: 1 }); keep[i & 1023] = o; s += o.date + o.args.length; }
  else if (variant === "escape_rest") for (let i = 0; i < n; i++) { const o = makeRest(i, { k: 1 }); keep[i & 1023] = o; s += o.date + o.args.length; }
  else if (variant === "read_arguments") for (let i = 0; i < n; i++) { const o = mergeArgs({ date: i }, keep); s += o.date; }
  else if (variant === "read_named") for (let i = 0; i < n; i++) { const o = mergeNamed({ date: i }, keep); s += o.date; }
  return s;
}
run(N / 5 | 0); const t0 = performance.now(); const cs = run(N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
