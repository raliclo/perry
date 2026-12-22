// A digest name OpenSSL does not know throws, and createSign and createVerify
// refuse a key that signs the message itself. No digest means the default one.
import * as crypto from "node:crypto";

const c: any = crypto;
const data = Buffer.from("message");
function show(label: string, run: () => any) {
  try {
    console.log(label, run());
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message);
  }
}
for (const [type, options] of [["rsa", { modulusLength: 1024 }], ["ec", { namedCurve: "P-256" }]] as [string, any][]) {
  const { publicKey, privateKey } = c.generateKeyPairSync(type, options);
  const signature = c.sign("sha256", data, privateKey);
  for (const digest of ["nope", "", "sha257"]) {
    show(`${type} sign ${digest}:`, () => c.sign(digest, data, privateKey).length);
    show(`${type} verify ${digest}:`, () => c.verify(digest, data, publicKey, signature));
    show(`${type} async sign ${digest}:`, () => c.sign(digest, data, privateKey, () => console.log("callback")));
  }
  for (const digest of [null, undefined]) {
    show(`${type} default:`, () => c.verify("sha256", data, publicKey, c.sign(digest, data, privateKey)));
    show(`${type} default verify:`, () => c.verify(digest, data, publicKey, signature));
  }
}
for (const digest of ["nope", ""]) {
  show("createSign:", () => typeof c.createSign(digest));
  show("createVerify:", () => typeof c.createVerify(digest));
}
const ed = c.generateKeyPairSync("ed25519");
show("ed25519 createSign:", () => c.createSign("sha256").update(data).sign(ed.privateKey));
show("ed25519 createSign hex:", () => c.createSign("sha512").sign(ed.privateKey, "hex"));
show("ed25519 createVerify:", () => c.createVerify("sha256").update(data).verify(ed.publicKey, Buffer.alloc(64)));
