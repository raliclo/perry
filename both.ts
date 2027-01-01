// argv: make | open | seal   — files in ./x ; runs under node and as a Perry binary
import * as c from "node:crypto";
import * as fs from "node:fs";
const a = c as any;
const mode = process.env.MODE;
const sets: [string, string, any][] = [
  ["rsa512", "rsa", { modulusLength: 512 }], ["rsa1024", "rsa", { modulusLength: 1024 }], ["rsa1025", "rsa", { modulusLength: 1025 }],
  ["rsa1031", "rsa", { modulusLength: 1031 }], ["rsa1032", "rsa", { modulusLength: 1032 }], ["rsa2048", "rsa", { modulusLength: 2048 }],
  ["rsa2048e3", "rsa", { modulusLength: 2048, publicExponent: 3 }],
  ["p256", "ec", { namedCurve: "P-256" }], ["p384", "ec", { namedCurve: "P-384" }], ["p521", "ec", { namedCurve: "P-521" }], ["x25519", "x25519", {}]];
const N = 40;
const rd = (f: string) => JSON.parse(fs.readFileSync("x/" + f, "utf8"));
if (mode === "make") {
  const keys: any = {};
  for (const [n, t, o] of sets) { const k = a.generateKeyPairSync(t, o); keys[n] = [k.privateKey.export({ type: "pkcs8", format: "pem" }), k.publicKey.export({ type: "spki", format: "pem" })]; }
  fs.mkdirSync("x", { recursive: true }); fs.writeFileSync("x/keys.json", JSON.stringify(keys));
} else if (mode === "seal") {
  const keys = rd("keys.json"), out: any = {};
  for (const [n] of sets) { out[n] = []; for (let i = 0; i < N; i++) { const r = a.encapsulate(keys[n][1]); out[n].push([r.ciphertext.toString("hex"), r.sharedKey.toString("hex")]); } }
  fs.writeFileSync("x/" + process.env.FILE, JSON.stringify(out));
} else if (mode === "open") {
  const keys = rd("keys.json"), s = rd(process.env.FILE);
  for (const [n] of sets) { let ok = 0, distinct = new Set(); for (const [ct, ss] of s[n]) { distinct.add(ct); try { if (a.decapsulate(keys[n][0], Buffer.from(ct, "hex")).toString("hex") === ss) ok++; } catch (e: any) { console.log(n, e.code); } } console.log(n, ok, "of", N, "distinct", distinct.size); }
} else {
  // deterministic differences: run with the same files under both
  const keys = rd("keys.json"), s = rd("node.json");
  const t = (l: string, f: () => any) => { try { const v = f(); console.log(l, "ok", Buffer.isBuffer(v) ? v.toString("hex") : v); } catch (e: any) { console.log(l, e.name, e.code, e.message); } };
  const big = (b: Buffer) => BigInt("0x" + b.toString("hex"));
  for (const [n, type] of sets) {
    const priv = c.createPrivateKey(keys[n][0]); const ct = Buffer.from(s[n][0][0], "hex");
    for (const i of [0, 1, 2, ct.length >> 1, ct.length - 1]) { const x = Buffer.from(ct); x[i] ^= 1; t(`${n} flip ${i}`, () => a.decapsulate(priv, x)); }
    for (const l of [0, 1, ct.length - 1]) t(`${n} len ${l}`, () => a.decapsulate(priv, ct.subarray(0, l)));
    t(`${n} plus 0`, () => a.decapsulate(priv, Buffer.concat([ct, Buffer.alloc(1)])));
    t(`${n} 0 before`, () => a.decapsulate(priv, Buffer.concat([Buffer.alloc(1), ct])));
    if (type === "rsa") {
      const m = big(Buffer.from((priv.export({ format: "jwk" }) as any).n, "base64url")); const L = ct.length;
      for (const v of [0n, 1n, 2n, 3n, 256n, 65536n, m - 3n, m - 2n, m - 1n, m, m + 1n]) { const h = v.toString(16); if (h.length <= 2 * L) t(`${n} value ${v < 99999n ? v : "m" + (v - m)}`, () => a.decapsulate(priv, Buffer.from(h.padStart(2 * L, "0"), "hex"))); }
    } else {
      const w = (ct.length - 1) / 2;
      if (type === "ec") {
        for (const tag of [0, 1, 2, 3, 4, 5, 6, 7, 8]) { const x = Buffer.from(ct); x[0] = tag; t(`${n} tag ${tag}`, () => a.decapsulate(priv, x)); }
        const x = Buffer.from(ct); x.fill(0, 1); t(`${n} zero point`, () => a.decapsulate(priv, x)); x.fill(255, 1); t(`${n} ff point`, () => a.decapsulate(priv, x));
        t(`${n} infinity`, () => a.decapsulate(priv, Buffer.from([0])));
        t(`${n} compressed`, () => a.decapsulate(priv, Buffer.concat([Buffer.from([2 + (ct[2 * w] & 1)]), ct.subarray(1, 1 + w)])));
      } else for (const f of [0, 1, 255]) { const x = Buffer.alloc(32); x[0] = f; t(`${n} low order ${f}`, () => a.decapsulate(priv, x)); }
    }
  }
  const p = Buffer.from(s.p256[0][0], "hex"), q = Buffer.from(s.p384[0][0], "hex");
  t("p256 with p384 point", () => a.decapsulate(keys.p256[0], q)); t("p384 with p256 point", () => a.decapsulate(keys.p384[0], p));
  const b = (v: bigint) => { let h = v.toString(16); if (h.length % 2) h = "0" + h; return Buffer.from(h, "hex").toString("base64url"); };
  for (const [n, e] of [[15n, 3n], [3n, 3n], [5n, 3n], [3233n, 17n], [(1n << 1023n) + 1n, 3n], [(1n << 1023n) + 2n, 3n]] as [bigint, bigint][])
    t(`small n ${n.toString(16).slice(0, 6)} ${n & 1n}`, () => { const r = a.encapsulate({ key: { kty: "RSA", n: b(n), e: b(e) }, format: "jwk" }); return [r.ciphertext.length, r.sharedKey.length].join(); });
  // every truncation of each DER form
  for (const n of ["rsa512", "p256", "p384", "x25519"]) {
    const priv = c.createPrivateKey(keys[n][0]), pub = c.createPublicKey(keys[n][1]);
    const forms: [string, Buffer][] = [["pkcs8", priv.export({ type: "pkcs8", format: "der" })], ["spki", pub.export({ type: "spki", format: "der" })]];
    if (n === "rsa512") forms.push(["pkcs1", priv.export({ type: "pkcs1", format: "der" })], ["pkcs1", pub.export({ type: "pkcs1", format: "der" })]);
    if (n[0] === "p") forms.push(["sec1", priv.export({ type: "sec1", format: "der" }) as Buffer]);
    forms.forEach(([type, der], i) => { for (let l = 0; l < der.length; l++) { const key = { key: der.subarray(0, l), format: "der", type };
      if (type !== "spki") t(`${n} ${type}${i} private ${l}`, () => a.createPrivateKey(key).type);
      t(`${n} ${type}${i} public ${l}`, () => a.createPublicKey(key).type); } });
  }
}
