import * as crypto from "node:crypto";

const key = "0123456789abcdef";
const iv = "123456789012";
function show(label: string, run: () => any) {
  try {
    const value = run();
    console.log(label, Buffer.isBuffer(value) ? value.toString("hex") : value);
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message);
  }
}
const seal = (cipher: any) => {
  cipher.final();
  return cipher.getAuthTag();
};
const gcm = (): any => crypto.createCipheriv("aes-128-gcm", key, iv);

// `options.encoding` is the encoding of a string key; a string IV is UTF-8.
for (const [text, encoding] of [
  ["\u00e9".repeat(16), "latin1"],
  ["00112233445566778899aabbccddeeff", "hex"],
  [Buffer.from(key).toString("base64"), "base64"],
  [key, undefined],
  [key, "nope"],
] as [string, any][]) {
  show(`key ${encoding}:`, () =>
    (crypto as any).createCipheriv("aes-128-cbc", text, key, { encoding }).final("hex"));
}
show("lone surrogate iv:", () =>
  crypto.createCipheriv("aes-128-cbc", key, "\ud800" + "a".repeat(13)).final("hex"));

for (const encoding of [undefined, "utf8", "latin1", "utf16le", "hex", "base64", "nope"] as any[]) {
  show(`aad ${encoding}:`, () => seal(gcm().setAAD("\u00e9a0", { encoding })));
}
show("aad lone surrogate:", () => seal(gcm().setAAD("a\ud800b")));
show("aad view:", () => seal(gcm().setAAD(Buffer.from("a0", "hex"), { encoding: "utf8" })));

for (const encoding of ["latin1", "hex", "base64", "utf16le", "nope"] as any[]) {
  show(`auth tag ${encoding}:`, () => {
    const cipher = gcm();
    const text = Buffer.concat([cipher.update("hi"), cipher.final()]);
    const decipher: any = crypto.createDecipheriv("aes-128-gcm", key, iv);
    const tag = cipher.getAuthTag();
    decipher.setAuthTag(tag.toString(encoding === "nope" ? "hex" : encoding), encoding);
    return decipher.update(text, undefined, "utf8") + decipher.final("utf8");
  });
}

for (const make of [crypto.createCipheriv, crypto.createDecipheriv] as any[]) {
  for (const data of [new ArrayBuffer(8), 8, null, {}]) {
    show("invalid data:", () => make("aes-128-cbc", key, key).update(data));
  }
  show("odd hex:", () => make("aes-128-cbc", key, key).update("abc", "hex"));
}
