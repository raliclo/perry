import { createPrivateKey, generateKeyPairSync } from "node:crypto";

// The passphrase is copied once every option is read: a later getter that
// changes it is seen.
const encoding = (passphrase: unknown, cipher = "aes-256-cbc") =>
  ({ type: "pkcs8", format: "pem", cipher, passphrase }) as any;
const passphrase = Buffer.alloc(8, "a");
const { privateKey } = generateKeyPairSync("ec", {
  privateKeyEncoding: encoding(passphrase),
  get namedCurve() {
    passphrase.fill("b");
    return "P-256";
  },
} as any) as any;
for (const candidate of ["aaaaaaaa", "bbbbbbbb"]) {
  try {
    console.log(candidate, createPrivateKey({ key: privateKey, passphrase: candidate }).asymmetricKeyType);
  } catch (e: any) {
    console.log(candidate, "throw", e.name, e.code);
  }
}

const key = generateKeyPairSync("ec", { namedCurve: "P-256" }).privateKey;
for (const [label, options] of [
  ["passphrase before cipher name", encoding(1, "nope")],
  ["unknown cipher", encoding("x", "nope")],
  ["jwk", { format: "jwk", passphrase: "x" }],
  ["passphrase getter throws", {
    format: "jwk",
    get passphrase() {
      throw new RangeError("from the getter");
    },
  }],
] as [string, any][]) {
  try {
    key.export(options);
    console.log(label, "ok");
  } catch (e: any) {
    console.log(label, "throw", e.name, e.code, e.message);
  }
}
