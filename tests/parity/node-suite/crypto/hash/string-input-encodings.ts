import * as crypto from "node:crypto";

// A string is read in its encoding by UTF-16 code unit, on every path that
// takes `data, inputEncoding`: inline chains, hash objects and the stream.
const texts: [string, string][] = [
  ["e-acute", "\u00e9"],
  ["emoji", "\u{1F600}"],
  ["lone surrogate", "a\ud800b"],
  ["cjk", "\u4e2d\u6587"],
  ["hex digits", "616263"],
  ["mixed base64", "YWJj_-+/=="],
  ["empty", ""],
];
const encodings: any[] = [
  undefined, "utf8", "UTF-8", "latin1", "binary", "ascii", "utf16le", "ucs2", "UCS-2",
  "hex", "base64", "base64url", "", null,
];

function show(label: string, run: () => any) {
  try {
    const value = run();
    console.log(label, Buffer.isBuffer(value) ? value.toString("hex") : value);
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message);
  }
}

for (const [name, text] of texts) {
  for (const encoding of encodings) {
    const label = `${name} ${String(encoding)}`;
    show(`hash ${label}:`, () => crypto.createHash("md5").update(text, encoding).digest("hex"));
    show(`hmac ${label}:`, () => crypto.createHmac("md5", "k").update(text, encoding).digest("hex"));
    show(`hash object ${label}:`, () => {
      const hash: any = [crypto.createHash("sha1")][0];
      hash.update(text, encoding);
      return hash.digest("hex");
    });
    show(`hash write ${label}:`, () => {
      const hash: any = crypto.createHash("md5");
      hash.write(text, encoding);
      hash.end();
      return hash.read();
    });
    show(`hmac end ${label}:`, () => {
      const hmac: any = crypto.createHmac("md5", "k");
      hmac.end(text, encoding);
      return hmac.read();
    });
  }
  show(`one-shot ${name}:`, () => crypto.hash("md5", text));
}

// `update` reads an unknown encoding, or one that is no string, as UTF-8.
for (const encoding of ["buffer", "nope", 5, {}, []] as any[]) {
  show(`unknown ${JSON.stringify(encoding)}:`, () =>
    crypto.createHash("md5").update("\u00e9", encoding).digest("hex"));
}
