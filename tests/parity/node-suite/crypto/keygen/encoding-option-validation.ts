// generateKeyPair refuses a key encoding that is no encoding of the key type,
// before it reads the options of that type.
import * as crypto from "node:crypto";

const generate: any = crypto.generateKeyPairSync;
function show(label: string, run: () => any) {
  try {
    const value = run();
    console.log(label, typeof value === "string" ? value.split("\n")[0] : typeof value);
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message);
  }
}
const types: [string, any][] = [
  ["ec", { namedCurve: "secp256k1" }],
  ["ed25519", {}],
  ["rsa", { modulusLength: 1024 }],
];
for (const [type, options] of types) {
  for (const [side, good, key] of [["publicKeyEncoding", "spki", "publicKey"], ["privateKeyEncoding", "pkcs8", "privateKey"]]) {
    const encode = (encoding: any) => () => generate(type, { ...options, [side]: encoding })[key];
    for (const format of ["pem", "jwk", "PEM", "nope", "", null, undefined, 5]) {
      show(`${type} ${side} format ${format}:`, encode({ type: good, format }));
    }
    for (const encodingType of ["spki", "pkcs8", "nope", "", null, undefined, 5]) {
      show(`${type} ${side} type ${encodingType}:`, encode({ type: encodingType, format: "pem" }));
    }
    for (const encodingType of ["nope", null, undefined, 5]) {
      show(`${type} ${side} jwk type ${encodingType}:`, encode({ type: encodingType, format: "jwk" }));
    }
    for (const encoding of [undefined, null, 5, "pem", true, {}, [], () => {}]) {
      show(`${type} ${side} ${typeof encoding}:`, encode(encoding));
    }
    if (type !== "rsa") show(`${type} ${side} pkcs1:`, encode({ type: "pkcs1", format: "pem" }));
    if (type !== "ec" && side === "privateKeyEncoding") show(`${type} sec1:`, encode({ type: "sec1", format: "pem" }));
  }
}

for (const paramEncoding of ["named", undefined, null, "nope", "", 5, {}, "NAMED"]) {
  show(`paramEncoding ${paramEncoding}:`, () => generate("ec", { namedCurve: "P-256", paramEncoding }).publicKey);
  show(`rsa paramEncoding ${paramEncoding}:`, () => generate("rsa", { modulusLength: 1024, paramEncoding }).publicKey);
}
show("curve after paramEncoding:", () => generate("ec", { namedCurve: "nope", paramEncoding: "nope" }));
show("curve type first:", () => generate("ec", { namedCurve: 5, paramEncoding: "nope" }));
show("encoding before curve:", () => generate("ec", { namedCurve: 5, publicKeyEncoding: { format: "nope" } }));
show("async:", () => (crypto as any).generateKeyPair("ec", { namedCurve: "P-256", publicKeyEncoding: 5 }, () => {}));
