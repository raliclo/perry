import * as crypto from "node:crypto";

const prime = crypto.getDiffieHellman("modp5").getPrime();
const dh = (): any => crypto.createDiffieHellman(prime, 2);
const bytes = Buffer.from("0102697f", "hex");
function show(label: string, run: () => any) {
  try {
    const value = run();
    console.log(label, Buffer.isBuffer(value) ? `Buffer ${value.toString("hex")}` : JSON.stringify(value));
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message);
  }
}

for (const encoding of ["hex", "HEX", "base64", "base64url", "latin1", "binary", "ascii", "utf16le", "ucs2", "utf8"] as any[]) {
  const text = bytes.toString(encoding);
  show(`setPrivateKey ${encoding}:`, () => {
    const pair = dh();
    pair.setPrivateKey(text, encoding);
    return pair.getPrivateKey();
  });
  show(`setPublicKey ${encoding}:`, () => {
    const pair = dh();
    pair.setPublicKey(text, encoding);
    return pair.getPublicKey();
  });
  show(`getPrivateKey ${encoding}:`, () => {
    const pair = dh();
    pair.setPrivateKey(bytes);
    return pair.getPrivateKey(encoding);
  });
  show(`getPrime ${encoding}:`, () => dh().getPrime(encoding).length);
  show(`getGenerator ${encoding}:`, () => dh().getGenerator(encoding));
  show(`computeSecret ${encoding}:`, () => {
    const pair = dh();
    pair.setPrivateKey(Buffer.from([5]));
    pair.generateKeys();
    return crypto.createHash("sha1").update(pair.computeSecret(text, encoding, "hex")).digest("hex");
  });
  show(`createDiffieHellman ${encoding}:`, () =>
    crypto.createDiffieHellman(prime.toString(encoding === "utf8" ? "latin1" : encoding), encoding === "utf8" ? "latin1" : encoding, 2)
      .getPrime().equals(prime));
}
show("latin1 high bytes:", () => {
  const pair = dh();
  pair.setPrivateKey("\u00e9\u00ff", "latin1");
  return pair.getPrivateKey("latin1");
});
show("output buffer:", () => {
  const pair = dh();
  pair.setPrivateKey(bytes);
  return pair.getPrivateKey("buffer");
});
show("unknown input:", () => dh().setPrivateKey("a", "nope"));
show("unknown output:", () => dh().getPrime("nope"));
show("number key:", () => dh().setPrivateKey(5));
