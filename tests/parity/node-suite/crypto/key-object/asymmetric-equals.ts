// #16347: KeyObject.prototype.equals on an asymmetric key. Another KeyObject
// compares (a key of another type is not equal); a non-KeyObject argument
// throws ERR_INVALID_ARG_TYPE, as it does for a secret key (#16342).
import * as crypto from "node:crypto";

const pairs: [string, crypto.KeyPairKeyObjectResult][] = [
  ["ed25519", crypto.generateKeyPairSync("ed25519")],
  ["rsa", crypto.generateKeyPairSync("rsa", { modulusLength: 1024 })],
  ["ec", crypto.generateKeyPairSync("ec", { namedCurve: "prime256v1" })],
];
const secret = crypto.createSecretKey(Buffer.from("Hello World"));

for (const [name, { publicKey, privateKey }] of pairs) {
  for (const [role, key, other] of [
    ["public", publicKey, privateKey],
    ["private", privateKey, publicKey],
  ] as const) {
    const label = `${name} ${role}`;
    console.log(label, "same key:", key.equals(key));
    console.log(label, "other key of the pair:", key.equals(other));
    console.log(label, "secret key:", key.equals(secret));
    const notKeys: [string, unknown][] = [
      ["Buffer", Buffer.from("x")],
      ["string", "x"],
      ["undefined", undefined],
      ["plain object", { type: role }],
    ];
    for (const [what, value] of notKeys) {
      try {
        console.log(label, what, "returned", key.equals(value as crypto.KeyObject));
      } catch (e) {
        const err = e as NodeJS.ErrnoException;
        console.log(label, what, "threw", err.name, err.code, err.message);
      }
    }
  }
}
