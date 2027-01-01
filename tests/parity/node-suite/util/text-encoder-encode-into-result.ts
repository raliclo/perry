// The object that encodeInto returns: an ordinary object with two own data
// properties, a new one for every call.
import { TextEncoder as UtilTextEncoder } from "node:util";

const dest = new Uint8Array(5);
for (const encoder of [new TextEncoder(), new UtilTextEncoder()] as any[]) {
  for (const text of ["", "abc", "too long for it", "€€", "a😀", "é"]) {
    const result = encoder.encodeInto(text, dest);
    console.log(JSON.stringify(text), JSON.stringify(result), Object.keys(result).join());
  }
  const first = encoder.encodeInto("ab", dest);
  const second = encoder.encodeInto("abc", dest);
  console.log(first === second, first.read, second.read);
  console.log(JSON.stringify(Object.getOwnPropertyDescriptors(first)));
  console.log(Object.getPrototypeOf(first) === Object.prototype, first.constructor === Object);

  first.read = "changed";
  first.extra = [1];
  delete first.written;
  first.written = null;
  console.log(JSON.stringify(first), JSON.stringify(second));
  Object.defineProperty(second, "written", { get: () => "getter", enumerable: true });
  console.log(JSON.stringify(second), JSON.stringify({ ...encoder.encodeInto("x", dest), y: 1 }));
  Object.freeze(second);
  try {
    second.read = 9;
  } catch (error: any) {
    console.log(error.name, second.read);
  }
  const seen: string[] = [];
  for (const key in encoder.encodeInto("abcd", dest)) seen.push(key);
  console.log(seen.join());
}

let read = 0;
let written = 0;
const encoder = new TextEncoder();
for (let i = 0; i < 20000; i++) {
  const result = encoder.encodeInto("é" + (i % 10), dest);
  read += result.read;
  written += result.written;
}
console.log(read, written);
