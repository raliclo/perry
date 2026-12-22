import * as crypto from "node:crypto";

// sign/verify `update`, `write` and `end` read a string in its encoding.
const { privateKey, publicKey } = crypto.generateKeyPairSync("rsa", {
  modulusLength: 1024,
  publicKeyEncoding: { type: "spki", format: "pem" },
  privateKeyEncoding: { type: "pkcs8", format: "pem" },
});
const texts = ["\u00e9", "a\ud800b", "\u{1F600}", "6162"];
const signatureOver = (data: Buffer) => crypto.sign("sha256", data, privateKey);

function show(label: string, run: () => any) {
  try {
    console.log(label, run());
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message);
  }
}

for (const encoding of [undefined, "utf8", "latin1", "ascii", "utf16le", "hex", "base64", "base64url"] as any[]) {
  for (const text of texts) {
    const label = `${JSON.stringify(text)} ${encoding}`;
    const want = signatureOver(Buffer.from(text, encoding));
    show(`sign.update ${label}:`, () =>
      crypto.createSign("sha256").update(text, encoding).sign(privateKey).equals(want));
    show(`sign.write ${label}:`, () => {
      const sign: any = crypto.createSign("sha256");
      sign.write(text, encoding);
      sign.end();
      return sign.sign(privateKey).equals(want);
    });
    show(`sign.end ${label}:`, () => {
      const sign: any = crypto.createSign("sha256");
      sign.end(text, encoding);
      return sign.sign(privateKey).equals(want);
    });
    show(`verify.update ${label}:`, () =>
      crypto.createVerify("sha256").update(text, encoding).verify(publicKey, want));
    show(`verify.write ${label}:`, () => {
      const verify: any = crypto.createVerify("sha256");
      verify.write(text, encoding);
      verify.end();
      return verify.verify(publicKey, want);
    });
  }
}

const lone = "a\ud800b" as any;
console.log("one-shot sign:", crypto.sign("sha256", lone, privateKey).equals(signatureOver(Buffer.from(lone))));
console.log("one-shot verify:", crypto.verify("sha256", lone, publicKey, signatureOver(Buffer.from(lone))));
for (const make of [() => crypto.createSign("sha256"), () => crypto.createVerify("sha256")]) {
  for (const data of [5, null, undefined, {}, new ArrayBuffer(4)] as any[]) {
    show("invalid data:", () => make().update(data));
  }
  show("unknown encoding:", () => typeof make().update("a", "nope" as any));
}
