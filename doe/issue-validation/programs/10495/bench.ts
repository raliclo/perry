// Reads that resolve on (or fall off) the prototype chain: absent keys, inherited data constants, String.prototype
const variant = process.argv[2] || "absent3"; const N = Number(process.argv[3] || "1000000");
class D { $L: string; $d: number; $y: number; constructor(v: number) { this.$L = "en"; this.$d = v; this.$y = v % 7; } clone() { return 1; } }
(D.prototype as any).DB = 26; (D.prototype as any).DM = 67108863; (D.prototype as any).DV = 67108864;
const objs: any[] = []; for (let i = 0; i < 64; i++) objs.push(new D(i));
const bags: any[] = [{ status: undefined }, { ttl: 5 }, {}, { start: 1 }];
const strs: any[] = ["foo@bar.com", "not-an-email", "https://example.com/p", "example"];
class Cache { ttl = 3; allowStale = false; updateAgeOnGet = false; v = 0;
  get(k: number, getOptions: any = {}) { const { allowStale = this.allowStale, updateAgeOnGet = this.updateAgeOnGet, status } = getOptions; this.v = (this.v + k + (allowStale ? 1 : 0) + (status ? 1 : 0)) | 0; return this.v; }
  plain(k: number) { this.v = (this.v + k + (this.allowStale ? 1 : 0)) | 0; return this.v; } }
const c = new Cache();
const V: Record<string, (n: number) => number> = {
  own3(n) { let a = 0; for (let i = 0; i < n; i++) { const o = objs[i & 63]; a += (o.$L ? 1 : 0) + (o.$d ? 1 : 0) + (o.$y ? 1 : 0); } return a; },
  absent3(n) { let a = 0; for (let i = 0; i < n; i++) { const o = objs[i & 63]; a += (o.$u ? 1 : 0) + (o.$offset ? 1 : 0) + (o.$x ? 1 : 0); } return a; },
  literal_absent3(n) { let a = 0; for (let i = 0; i < n; i++) { const o = bags[i & 3]; a += (o.ttl === undefined ? 1 : 0) + (o.start === undefined ? 1 : 0) + (o.size === undefined ? 1 : 0); } return a; },
  proto_data3(n) { let a = 0; for (let i = 0; i < n; i++) { const o = objs[i & 63]; a = ((a + o.DB) % o.DV) & o.DM; } return a; },
  str_ctor_name(n) { let a = 0; for (let i = 0; i < n; i++) { const s = strs[i & 3]; if (s.constructor.name !== "String") throw new TypeError("x"); a += s.length; } return a; },
  str_length(n) { let a = 0; for (let i = 0; i < n; i++) { const s = strs[i & 3]; a += s.length; } return a; },
  lru_get_opts(n) { let a = 0; for (let i = 0; i < n; i++) a = c.get(i); return a; },
  lru_plain(n) { let a = 0; for (let i = 0; i < n; i++) a = c.plain(i); return a; },
};
V[variant](N / 5 | 0); c.v = 0; const t0 = performance.now(); const cs = V[variant](N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
