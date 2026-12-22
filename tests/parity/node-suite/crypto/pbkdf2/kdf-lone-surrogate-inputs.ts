import * as crypto from "node:crypto";

// A lone surrogate is U+FFFD in the UTF-8 bytes of a string input.
for (const text of ["a\ud800b", "\udc00", "\u00e9", "\u{1F600}"]) {
  const bytes = Buffer.from(text);
  const same = (derive: (input: any) => any) =>
    Buffer.from(derive(text)).equals(Buffer.from(derive(bytes)));
  console.log("bytes:", bytes.toString("hex"));
  console.log("pbkdf2:", same((v) => crypto.pbkdf2Sync(v, v, 1, 16, "sha1")));
  console.log("scrypt:", same((v) => crypto.scryptSync(v, v, 16, { N: 2 })));
  console.log("hkdf:", same((v) => crypto.hkdfSync("sha1", v, v, v, 16)));
  console.log("hmac key:", same((v) => crypto.createHmac("sha1", v).update("x").digest()));
  try {
    crypto.timingSafeEqual(text as any, text as any);
    console.log("timingSafeEqual accepted a string");
  } catch (error: any) {
    console.log("timingSafeEqual:", error.name, error.code, error.message);
  }
}
