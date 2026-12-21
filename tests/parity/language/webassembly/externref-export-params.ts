// An exported function whose signature carries `externref` takes and returns
// any JavaScript value, with null as the null reference (#17167).
// (module
//   (import "env" "log" (func (param externref)))
//   (func (export "f") (param externref) local.get 0 call 0)
//   (func (export "id") (param externref) (result externref) local.get 0)
//   (func (export "g") (param i32) (result i32) local.get 0 i32.const 1 i32.add))
const bytes = new Uint8Array([
  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
  0x01, 0x0f, 0x03, 0x60, 0x01, 0x6f, 0x00, 0x60, 0x01, 0x6f, 0x01, 0x6f, 0x60, 0x01, 0x7f, 0x01, 0x7f,
  0x02, 0x0b, 0x01, 0x03, 0x65, 0x6e, 0x76, 0x03, 0x6c, 0x6f, 0x67, 0x00, 0x00,
  0x03, 0x04, 0x03, 0x00, 0x01, 0x02,
  0x07, 0x0e, 0x03, 0x01, 0x66, 0x00, 0x01, 0x02, 0x69, 0x64, 0x00, 0x02, 0x01, 0x67, 0x00, 0x03,
  0x0a, 0x15, 0x03, 0x06, 0x00, 0x20, 0x00, 0x10, 0x00, 0x0b, 0x04, 0x00, 0x20, 0x00, 0x0b,
  0x07, 0x00, 0x20, 0x00, 0x41, 0x01, 0x6a, 0x0b,
]);
const seen: unknown[] = [];
const { instance } = await WebAssembly.instantiate(bytes, { env: { log: (v: unknown) => seen.push(v) } });
const ex = instance.exports as any;
console.log("i32", ex.g(41));
const obj = { name: "logger" };
const fn = () => "crypto";
const values: unknown[] = [null, undefined, obj, fn, "text", 42, 1.5, true, 10n, Symbol.for("s")];
for (const v of values) {
  ex.f(v);
  const back = ex.id(v);
  console.log(typeof v, back === v, seen[seen.length - 1] === v);
}
console.log("same object", ex.id(obj) === obj, ex.id(obj).name);
// Many objects held only by wasm-side references survive collections.
const kept: unknown[] = [];
for (let i = 0; i < 2000; i++) kept.push(ex.id({ i, pad: new Array(8).fill(i) }));
let ok = true;
for (let i = 0; i < kept.length; i++) if ((kept[i] as any).i !== i) ok = false;
console.log("kept", kept.length, ok);
