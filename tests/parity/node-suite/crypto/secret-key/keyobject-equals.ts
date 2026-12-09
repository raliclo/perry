// #16342: KeyObject.prototype.equals on a secret key compares KeyObjects; it
// is not Buffer.prototype.equals. A KeyObject of another type is not equal,
// and only a non-KeyObject argument throws.
import * as crypto from "node:crypto";

const key = crypto.createSecretKey(Buffer.from("Hello World"));
const same = crypto.createSecretKey(Buffer.from("Hello World"));
const different = crypto.createSecretKey(Buffer.from("Hello Worle"));
const { publicKey } = crypto.generateKeyPairSync("ed25519");

console.log("same bytes:", key.equals(same));
console.log("different bytes:", key.equals(different));
console.log("other key type:", key.equals(publicKey));

const notKeys: [string, unknown][] = [
  ["Buffer", Buffer.from("Hello World")],
  ["Uint8Array", new Uint8Array(3)],
  ["string", "Hello World"],
  ["undefined", undefined],
];
for (const [label, value] of notKeys) {
  try {
    console.log(label, "returned", key.equals(value as crypto.KeyObject));
  } catch (e) {
    const err = e as NodeJS.ErrnoException;
    console.log(label, "threw", err.name, err.code, err.message);
  }
}

// Buffer.prototype.equals keeps its own argument check (#14517).
console.log("Buffer.equals:", Buffer.from("ab").equals(Buffer.from("ab")));
try {
  Buffer.from("ab").equals(key as unknown as Buffer);
  console.log("Buffer.equals(secret key) returned");
} catch (e) {
  const err = e as NodeJS.ErrnoException;
  console.log("Buffer.equals(secret key) threw", err.code, err.message.split(". Received")[0]);
}
