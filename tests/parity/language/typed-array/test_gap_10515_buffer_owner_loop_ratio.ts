// #10515: a counted loop over a `Uint8Array` parameter runs at the same speed
// whether the argument is a plain Uint8Array or a Node Buffer. A Buffer is a
// Uint8Array whose prototype is Buffer.prototype, and an integer index never
// reaches the prototype, so both take the same byte loop.
//
// The check times the same refill over each kind in one program. Equal paths
// give a ratio near 1 on any machine; a Buffer argument that misses the byte
// loop costs several times more. The limit, 3, sits between the two. Timings
// are the minimum of up to five repeats, and only the verdict is printed on
// success, so the output is the same on Node and Perry.

function refill(b: Uint8Array, cc: Uint8Array): number {
  for (let i = 0; i < b.length; i++) b[i] = cc[b[i] & 63];
  return b[7];
}

const ALPHA = "useandom-26T198340PX75pxJACKVERYMINDBUSHWOLF_GQZbfghjklqvwyzrict";
const cc = new Uint8Array(64);
for (let i = 0; i < 64; i++) cc[i] = ALPHA.charCodeAt(i);

const L = 32768;
function pool(make: (n: number) => Uint8Array): Uint8Array {
  const p = make(L);
  for (let i = 0; i < L; i++) p[i] = (i * 7) & 255;
  return p;
}
const plain = pool((n) => new Uint8Array(n));
const buffer = pool((n) => Buffer.alloc(n));

function timed(p: Uint8Array, rounds: number): { ms: number; sum: number } {
  let sum = 0;
  const t0 = performance.now();
  for (let r = 0; r < rounds; r++) {
    p[0] = r & 255;
    sum = (sum + refill(p, cc)) % 1000000007;
  }
  return { ms: performance.now() - t0, sum };
}

const ROUNDS = 200;
timed(plain, 20);
timed(buffer, 20);
let plainMs = Infinity;
let bufferMs = Infinity;
let plainSum = 0;
let bufferSum = 0;
const started = performance.now();
for (let rep = 0; rep < 5; rep++) {
  const a = timed(plain, ROUNDS);
  const b = timed(buffer, ROUNDS);
  plainMs = Math.min(plainMs, a.ms);
  bufferMs = Math.min(bufferMs, b.ms);
  plainSum = a.sum;
  bufferSum = b.sum;
  if (performance.now() - started > 3000) break;
}

console.log("checksums", plainSum, bufferSum, plain[7], buffer[7], Buffer.isBuffer(buffer), Buffer.isBuffer(plain));
const LIMIT = 3;
const ratio = bufferMs / Math.max(plainMs, 0.5);
if (ratio <= LIMIT) {
  console.log("buffer_owner_loop: a Buffer argument takes the Uint8Array byte loop");
} else {
  console.log(
    "buffer_owner_loop: a Buffer argument is slower than a Uint8Array: " + bufferMs.toFixed(1) + " ms vs " +
      plainMs.toFixed(1) + " ms (ratio " + ratio.toFixed(2) + ", limit " + LIMIT + ")",
  );
}
