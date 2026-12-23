import crypto from "node:crypto";

// createMac checks the algorithm, then each option as it reads it, then the
// key, and copies the key last.
const key = () => Buffer.alloc(16, 3);
function report(label: string, fn: () => unknown) {
  try {
    console.log(label, fn());
  } catch (e: any) {
    console.log(label, "throw", e.name, e.code, e.message);
  }
}

report("algorithm before options", () => crypto.createMac(1 as any, 1 as any, 1 as any));
report("options before key", () => crypto.createMac("nope", 1 as any, 1 as any));
report("option before key", () => crypto.createMac("nope", 1 as any, { digest: 1 as any }));
report("empty digest before key", () => crypto.createMac("nope", 1 as any, { digest: "" }));
report("key before unknown MAC", () => crypto.createMac("nope", 1 as any, { digest: "sha256" }));
report("digest before outputLength", () =>
  crypto.createMac("hmac", key(), { digest: 1 as any, outputLength: -1 }));

// Only undefined omits an option.
for (const name of ["digest", "cipher", "iv", "customization", "salt", "outputLength"]) {
  for (const value of [null, false, true]) {
    report(`${name} ${value}`, () => crypto.createMac("hmac", key(), { digest: "sha256", [name]: value } as any));
  }
}

const log: string[] = [];
const logged = {};
for (const name of ["outputLength", "salt", "customization", "iv", "cipher", "digest"]) {
  Object.defineProperty(logged, name, {
    get() {
      log.push(name);
      return name === "digest" ? "sha256" : undefined;
    },
  });
}
crypto.createMac("hmac", key(), logged);
console.log("read:", log.join(","));

report("getter throws before the key is checked", () =>
  crypto.createMac("hmac", 1 as any, {
    get digest(): string {
      throw new RangeError("from the getter");
    },
  }));

// A getter that changes the key, or an option read before it, is seen.
const changed = key();
const mac = crypto.createMac("hmac", changed, {
  get digest() {
    changed.fill(9);
    return "sha256";
  },
});
const expected = crypto.createHmac("sha256", Buffer.alloc(16, 9)).update("abc").digest("hex");
console.log("changed key:", mac.update("abc").final("hex") === expected);

const customization = Buffer.from("before");
const kmac = crypto.createMac("KMAC128", key(), {
  customization,
  get outputLength() {
    customization.write("after!");
    return 32;
  },
});
const after = { customization: Buffer.from("after!"), outputLength: 32 };
console.log("changed customization:",
  kmac.update("abc").final("hex") === crypto.createMac("KMAC128", key(), after).update("abc").final("hex"));
