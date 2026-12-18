// atob/btoa read off the node:buffer module object, as a value and once the
// namespace escapes, run the WHATWG base64 helpers (#17236).
import * as buffer from "node:buffer";

const mod: any = buffer;
console.log("escaped Blob typeof:", typeof mod.Blob);
console.log("namespace atob:", buffer.atob("aGVsbG8="));
console.log("namespace btoa:", buffer.btoa("hello"));
const atob = mod.atob;
const btoa = mod.btoa;
console.log("value typeof:", typeof atob, typeof btoa);
console.log("value atob:", atob("cGVycnk="));
console.log("value btoa:", btoa("perry"));
console.log("dynamic key:", mod["at" + "ob"]("Zm9v"), mod["bt" + "oa"]("foo"));
console.log("high byte:", mod.atob("/w==").charCodeAt(0));
try {
  mod.btoa("\u0100");
} catch (e: any) {
  console.log("btoa invalid:", e.name);
}
