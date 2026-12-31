// mysql2 lib/packets/packet.js Packet.MockBuffer(): shadow every Buffer method with a noop expando
const variant = process.argv[2] || "buffer"; const N = Number(process.argv[3] || "20000");
const T = ["UInt8", "Uint8", "Int8", "UInt16LE", "UInt16BE", "Uint16LE", "Uint16BE", "Int16LE", "Int16BE", "UInt32LE", "UInt32BE",
  "Uint32LE", "Uint32BE", "Int32LE", "Int32BE", "FloatLE", "FloatBE", "DoubleLE", "DoubleBE", "BigInt64LE", "BigInt64BE",
  "BigUInt64LE", "BigUInt64BE", "UIntLE", "UIntBE", "IntLE", "IntBE"];
const OPS: string[] = ["toString", "copy", "equals", "compare", "indexOf", "lastIndexOf", "includes", "fill", "write",
  "toJSON", "subarray", "slice", "swap16", "swap32", "swap64"];
for (const t of T) OPS.push("read" + t, "write" + t); // 69 method names present on Buffer.prototype in Node and Perry
function P(this: any) {} for (const op of OPS) (P.prototype as any)[op] = function () {};
function mock(): any {
  const noop = function () {};
  const res: any = variant === "object" ? new (P as any)() : Buffer.alloc(0);
  if (variant === "forin") { for (const op in Buffer.prototype) if (typeof res[op] === "function") res[op] = noop; }
  else for (let j = 0; j < OPS.length; j++) { const op = OPS[j]; if (typeof res[op] === "function") res[op] = noop; }
  return res;
}
function run(n: number): number { let s = 0; for (let i = 0; i < n; i++) { const b = mock(); s += b.writeUInt8 === b.readUInt8 ? 1 : 0; } return s; }
run(N / 5 | 0); const t0 = performance.now(); const cs = run(N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(1)}`);
