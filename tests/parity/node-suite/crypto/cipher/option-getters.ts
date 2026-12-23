import { createCipheriv, createDecipheriv } from "node:crypto";

// The key is copied after the options are read, so a getter that changes it is
// seen.
const iv = Buffer.alloc(12, 2);
const encrypt = (key: Buffer, options: any) => {
  const cipher = createCipheriv("aes-128-gcm", key, iv, options);
  const data = cipher.update("abc", "utf8", "hex") + cipher.final("hex");
  return [data, cipher.getAuthTag().toString("hex")];
};
const changed = (key: Buffer, name: string, value: unknown) =>
  Object.defineProperty({}, name, {
    get() {
      key.fill(9);
      return value;
    },
  });
const [data, tag] = encrypt(Buffer.alloc(16, 9), {});
for (const [name, value] of [["authTagLength", 16], ["encoding", undefined]] as const) {
  const key = Buffer.alloc(16, 1);
  console.log("cipher", name, encrypt(key, changed(key, name, value)).join() === `${data},${tag}`);
  key.fill(1);
  const decipher = createDecipheriv("aes-128-gcm", key, iv, changed(key, name, value) as any);
  decipher.setAuthTag(Buffer.from(tag, "hex"));
  console.log("decipher", name, decipher.update(data, "hex", "utf8") + decipher.final("utf8"));
}

for (const create of [createCipheriv, createDecipheriv]) {
  try {
    create("aes-128-gcm", Buffer.alloc(16), iv, {
      get authTagLength(): number {
        throw new RangeError("from the getter");
      },
    });
  } catch (e: any) {
    console.log("getter throws:", e.name, e.message);
  }
}
