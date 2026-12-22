import { Buffer } from "node:buffer";

// Buffer reads a string by UTF-16 code unit; a lone surrogate is U+FFFD in
// UTF-8.
const texts = ["\u00e9", "\u{1F600}", "a\ud800b", "\udc00", "\u4e2d\u0416", "plain", ""];
const encodings: any[] = ["utf8", "latin1", "binary", "ascii", "utf16le", "ucs2", "hex", "base64"];

for (const text of texts) {
  const label = JSON.stringify(text);
  console.log(label, "default", Buffer.from(text).toString("hex"));
  for (const encoding of encodings) {
    const bytes = Buffer.from(text, encoding);
    console.log(label, encoding, bytes.toString("hex"), Buffer.byteLength(text, encoding));
    if (encoding === "hex" || encoding === "base64") continue;
    const target = Buffer.alloc(14);
    console.log(" write", target.write(text, 1, encoding), target.toString("hex"));
    if (text === "") continue;
    console.log(" fill", Buffer.alloc(9).fill(text, encoding).toString("hex"));
    console.log(" fill offset", Buffer.alloc(9).fill(text, 2, encoding).toString("hex"));
    console.log(" fill range", Buffer.alloc(9).fill(text, 2, 7, encoding).toString("hex"));
    console.log(" alloc", Buffer.alloc(9, text, encoding).toString("hex"));
    const haystack = Buffer.concat([Buffer.from([1, 2]), bytes]);
    console.log(" indexOf", haystack.indexOf(text, 0, encoding), haystack.includes(text, 0, encoding));
  }
}
console.log("literal", Buffer.from("\u{1F600}", "latin1").toString("hex"), Buffer.from("a\ud800b", "utf16le").toString("hex"));
