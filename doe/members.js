// Buffer members through an object field, as binary readers call them.
const text = Buffer.from('hello world, this is a row of text 12345678 and some more ascii!!'.repeat(64))
const buf = Buffer.alloc(text.length); text.copy(buf)
const viewed = Buffer.alloc(text.length); text.copy(viewed); if (!viewed.buffer) throw 1
const o = { buffer: buf, encoding: 'utf-8', offset: 0 }
const kinds = { owner: buf, view: buf.subarray(0), touched: viewed }
const N = buf.length - 64
const loads = {
  readUInt8() { let s = 0; for (let i = 0; i < N; i++) { o.offset = i; s += o.buffer.readUInt8(o.offset) } return s },
  readInt32BE() { let s = 0; for (let i = 0; i < N; i++) { o.offset = i; s += o.buffer.readInt32BE(o.offset) } return s },
  readDoubleLE() { let s = 0; for (let i = 0; i < N; i++) { o.offset = i; if (o.buffer.readDoubleLE(o.offset) > 1) s++ } return s },
  writeInt32BE() { let s = 0; for (let i = 0; i < N; i++) { o.offset = i & ~3; s += o.buffer.writeInt32BE(o.buffer.readInt32BE(o.offset), o.offset) } return s },
  readBigInt64BE() { let s = 0; for (let i = 0; i < N; i++) { o.offset = i; if (o.buffer.readBigInt64BE(o.offset) > 5n) s++ } return s },
  readUIntBE() { let s = 0; for (let i = 0; i < N; i++) { o.offset = i; s += o.buffer.readUIntBE(o.offset, 3) } return s },
  toString() { let s = 0; for (let i = 0; i < N; i++) { o.offset = i; s += o.buffer.toString(o.encoding, o.offset, o.offset + 12).length } return s },
  utf8Slice() { let s = 0; for (let i = 0; i < N; i++) { o.offset = i; s += o.buffer.utf8Slice(o.offset, o.offset + 12).length } return s },
  hex() { let s = 0; for (let i = 0; i < N; i++) { o.offset = i; s += o.buffer.toString('hex', o.offset, o.offset + 12).length } return s },
  slice() { let s = 0; for (let i = 0; i < N; i++) { o.offset = i; s += o.buffer.slice(o.offset, o.offset + 12).length } return s },
  subarray() { let s = 0; for (let i = 0; i < N; i++) { o.offset = i; s += o.buffer.subarray(o.offset, o.offset + 12).length } return s },
}
const [name, kind, count] = process.argv.slice(2)
o.buffer = kinds[kind]
let out = loads[name]()
const t0 = process.cpuUsage()
for (let i = 0; i < +count; i++) out = loads[name]()
const c = process.cpuUsage(t0)
console.log(out, 'ms=' + ((c.user + c.system) / 1000).toFixed(2))
