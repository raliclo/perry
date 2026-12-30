// Property ADD (a key the receiver does not have yet) vs overwrite vs literal with all keys
const variant = process.argv[2] || "add8"; const N = Number(process.argv[3] || "1000000");
const keep: any[] = new Array(1024);
function init(o: any, t: number) { o.$y = t % 7; o.$M = t % 11; o.$D = t % 13; o.$W = t % 5; o.$H = t % 3; o.$m = t % 17; o.$s = t % 19; o.$ms = t % 23; }
class Dayjs { $L = "en"; init(t: number) { const s: any = this; s.$y = t % 7; s.$M = t % 11; s.$D = t % 13; s.$W = t % 5; s.$H = t % 3; s.$m = t % 17; s.$s = t % 19; s.$ms = t % 23; } }
const reuse: any = {}; init(reuse, 1);
function withDefault(k: number, opts: any = {}) { opts.status = k & 1; return opts.status; }
const defaults: any = { protocols: 1, require_tld: true, require_protocol: false, require_host: true, require_port: false, allow_underscores: false, allow_trailing_dot: false, max_allowed_length: 2084 };
function merge(obj: any, defs: any): any { if (typeof obj !== "object" || obj === null) obj = {}; for (const key in defs) { if (typeof obj[key] === "undefined") obj[key] = defs[key]; } return obj; }
const KS = ["$y","$M","$D","$W","$H","$m","$s","$ms"];
const V: Record<string, (n: number) => number> = {
  add8(n) { let a = 0; for (let i = 0; i < n; i++) { const o: any = {}; init(o, i); keep[i & 1023] = o; a += o.$m + o.$ms; } return a; },
  overwrite8(n) { let a = 0; for (let i = 0; i < n; i++) { const o: any = reuse; init(o, i); keep[i & 1023] = o; a += o.$m + o.$ms; } return a; },
  literal8(n) { let a = 0; for (let i = 0; i < n; i++) { const t = i; const o: any = { $y: t % 7, $M: t % 11, $D: t % 13, $W: t % 5, $H: t % 3, $m: t % 17, $s: t % 19, $ms: t % 23 }; keep[i & 1023] = o; a += o.$m + o.$ms; } return a; },
  method_add8(n) { let a = 0; for (let i = 0; i < n; i++) { const d: any = new Dayjs(); d.init(i); keep[i & 1023] = d; a += d.$m + d.$ms; } return a; },
  default_param_add(n) { let a = 0; for (let i = 0; i < n; i++) a += withDefault(i); return a; },
  method_new(n) { let a = 0; for (let i = 0; i < n; i++) { const d: any = new Dayjs(); keep[i & 1023] = d; a += d.$L.length; } return a; },
  dyn_add8(n) { let a = 0; for (let i = 0; i < n; i++) { const o: any = {}; for (let k = 0; k < 8; k++) o[KS[k]] = i; keep[i & 1023] = o; a += o.$m; } return a; },
  esc1(n) { let a = 0; for (let i = 0; i < n; i++) { const o: any = {}; keep[0] = o; o.a = i; a += o.a; } return a; },
  esc4(n) { let a = 0; for (let i = 0; i < n; i++) { const o: any = {}; keep[0] = o; o.a = i; o.b = i; o.c = i; o.d = i; a += o.a; } return a; },
  loop(n) { let a = 0; for (let i = 0; i < n; i++) { keep[i & 1023] = i; a += i; } return a; },
  merge_forin(n) { let a = 0; for (let i = 0; i < n; i++) { const o = merge(undefined, defaults); keep[i & 1023] = o; a += o.max_allowed_length + (o.require_tld ? 1 : 0); } return a; },
};
V[variant](N / 5 | 0); const t0 = performance.now(); const cs = V[variant](N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
