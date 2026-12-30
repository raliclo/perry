// Typed arrays reached through `any` parameters, as in the inner loop of bcryptjs, then the
// same loop with declared types. The declared one is the floor of the other.

function encipherUntyped(lr: any, off: number, P: any, S: any): void {
  let n: number;
  let l = lr[off];
  let r = lr[off + 1];
  l ^= P[0];
  let i = 0;
  while (i < 16) {
    n = S[l >>> 24];
    n += S[0x100 | ((l >> 16) & 0xff)];
    n ^= S[0x200 | ((l >> 8) & 0xff)];
    n += S[0x300 | (l & 0xff)];
    r ^= n ^ P[++i];
    n = S[r >>> 24];
    n += S[0x100 | ((r >> 16) & 0xff)];
    n ^= S[0x200 | ((r >> 8) & 0xff)];
    n += S[0x300 | (r & 0xff)];
    l ^= n ^ P[++i];
  }
  lr[off] = r ^ P[17];
  lr[off + 1] = l;
}

function encipherTyped(
  lr: number[],
  off: number,
  P: Int32Array,
  S: Int32Array,
): void {
  let n: number;
  let l = lr[off];
  let r = lr[off + 1];
  l ^= P[0];
  let i = 0;
  while (i < 16) {
    n = S[l >>> 24];
    n += S[0x100 | ((l >> 16) & 0xff)];
    n ^= S[0x200 | ((l >> 8) & 0xff)];
    n += S[0x300 | (l & 0xff)];
    r ^= n ^ P[++i];
    n = S[r >>> 24];
    n += S[0x100 | ((r >> 16) & 0xff)];
    n ^= S[0x200 | ((r >> 8) & 0xff)];
    n += S[0x300 | (r & 0xff)];
    l ^= n ^ P[++i];
  }
  lr[off] = r ^ P[17];
  lr[off + 1] = l;
}

const P = new Int32Array(18);
const S = new Int32Array(1024);
for (let i = 0; i < P.length; i++) P[i] = (i * 40503 + 7) | 0;
for (let i = 0; i < S.length; i++) S[i] = (i * 2654435761) | 0;
const kind = process.argv[2], len = Number(process.argv[3]), calls = Number(process.argv[4]);
const lr: number[] = [0x01234567, 0x89abcdef]; while (lr.length < len) lr.push(lr.length);
const t0 = performance.now();
if (kind === "typed") for (let c = 0; c < calls; c++) encipherTyped(lr, 0, P, S);
else for (let c = 0; c < calls; c++) encipherUntyped(lr, 0, P, S);
console.log(kind, len, lr[0], `ms=${(performance.now() - t0).toFixed(1)}`);
