// createPublicKey, createPrivateKey, sign and verify read DER, as bytes or as
// a string in `encoding`.
import * as crypto from "node:crypto";

const c: any = crypto;
function show(label: string, run: () => any) {
  try {
    console.log(label, run());
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message);
  }
}
const pair = c.generateKeyPairSync("rsa", { modulusLength: 1024 });
const ec = c.generateKeyPairSync("ec", { namedCurve: "P-256" });
const spki = pair.publicKey.export({ type: "spki", format: "der" });
const pkcs8 = pair.privateKey.export({ type: "pkcs8", format: "der" });
const sec1 = ec.privateKey.export({ type: "sec1", format: "der" });
const describe = (key: any) => `${key.type} ${key.asymmetricKeyType}`;

for (const [label, input] of [
  ["spki", { key: spki, type: "spki" }],
  ["Uint8Array", { key: new Uint8Array(spki), type: "spki" }],
  ["ArrayBuffer", { key: new Uint8Array(spki).buffer, type: "spki" }],
  ["base64", { key: spki.toString("base64"), type: "spki", encoding: "base64" }],
  ["hex", { key: spki.toString("hex"), type: "spki", encoding: "hex" }],
  ["latin1", { key: spki.toString("latin1"), type: "spki", encoding: "latin1" }],
  ["private pkcs8", { key: pkcs8, type: "pkcs8" }],
  ["private sec1", { key: sec1, type: "sec1" }],
  ["no type", { key: spki }],
  ["unknown type", { key: spki, type: "nope" }],
] as [string, any][]) {
  show(`public ${label}:`, () => describe(c.createPublicKey({ ...input, format: "der" })));
}
for (const [label, input] of [
  ["pkcs8", { key: pkcs8, type: "pkcs8" }],
  ["sec1", { key: sec1, type: "sec1" }],
  ["pkcs8 named pkcs1", { key: pkcs8, type: "pkcs1" }],
  ["base64", { key: pkcs8.toString("base64"), type: "pkcs8", encoding: "base64" }],
  ["spki type", { key: spki, type: "spki" }],
  ["no type", { key: pkcs8 }],
] as [string, any][]) {
  show(`private ${label}:`, () => describe(c.createPrivateKey({ ...input, format: "der" })));
}
show("unknown format:", () => c.createPublicKey({ key: spki, format: "nope", type: "spki" }));
for (const [create, key, type] of [[c.createPublicKey, Buffer.from("no key"), "spki"], [c.createPrivateKey, spki, "pkcs8"]]) {
  try {
    create({ key, format: "der", type });
    console.log("accepted");
  } catch (error: any) {
    console.log("unreadable:", error.name, error.code.startsWith("ERR_OSSL_"));
  }
}
show("equals:", () => c.createPrivateKey({ key: pkcs8, format: "der", type: "pkcs8" }).equals(pair.privateKey));

const encrypted = pair.privateKey.export({ type: "pkcs8", format: "der", cipher: "aes-256-cbc", passphrase: "secret" });
for (const passphrase of ["secret", Buffer.from("secret"), "wrong", undefined]) {
  show(`passphrase ${passphrase}:`, () => describe(c.createPrivateKey({ key: encrypted, format: "der", type: "pkcs8", passphrase })));
}
const data = Buffer.from("message");
const signature = c.sign("sha256", data, { key: pkcs8, format: "der", type: "pkcs8" });
show("verify:", () => c.verify("sha256", data, { key: spki, format: "der", type: "spki" }, signature));
const stream = c.createSign("sha256").update(data).sign({ key: sec1, format: "der", type: "sec1" });
show("stream verify:", () => c.createVerify("sha256").update(data).verify(ec.publicKey, stream));
