import * as crypto from "node:crypto";

// `options.encoding` is the encoding of a string key.
const data = "message";
const digest = (key: any, options?: any) =>
  crypto.createHmac("sha256", key, options).update(data).digest("hex");

for (const key of ["\u00e9", "a\ud800b", "\u{1F600}", "6b6579"]) {
  console.log("default:", digest(key));
  for (const encoding of ["utf8", "latin1", "ascii", "utf16le", "hex", "base64", "buffer", undefined, null]) {
    console.log(`${encoding}:`, digest(key, { encoding }));
  }
}
console.log("literal:", crypto.createHmac("sha256", "6b6579", { encoding: "hex" }).update("x").digest("hex"));
const hmac: any = crypto.createHmac("md5", "6b6579", { encoding: "hex" } as any);
hmac.update("x");
console.log("object:", hmac.digest("hex"));
console.log("other options:", digest("key", { highWaterMark: 4 }));
console.log("buffer key:", digest(Buffer.from("key"), { encoding: "hex" }));

const method: string = "createHmac";
console.log("by name:", (crypto as any)[method]("md5", "6b6579", { encoding: "hex" }).update("x").digest("hex"));

for (const encoding of ["nope", 5, {}]) {
  try {
    digest("key", { encoding });
    console.log("accepted");
  } catch (error: any) {
    console.log(error.name, error.code, error.message);
  }
}
