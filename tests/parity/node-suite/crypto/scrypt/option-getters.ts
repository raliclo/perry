import { createHash, scrypt, scryptSync } from "node:crypto";

// The password is copied after the options are read: a getter that changes it
// is seen, and one that runs other calls does not disturb it.
const salt = "salt";
const expected = scryptSync(Buffer.alloc(16, 9), salt, 16, { N: 16 });
const changed = (password: Buffer) => ({
  get N() {
    password.fill(9);
    return 16;
  },
});
const first = Buffer.alloc(16, 1);
console.log("changed sync:", scryptSync(first, salt, 16, changed(first)).equals(expected));
const second = Buffer.alloc(16, 1);
await new Promise<void>((resolve) => scrypt(second, salt, 16, changed(second), (err, key) => {
  console.log("changed async:", err, key.equals(expected));
  resolve();
}));

const busy = {
  get N() {
    for (let i = 0; i < 40; i++) {
      createHash("sha1").update("t" + i).digest("hex");
      scryptSync("p" + i, "s" + i, 8, { N: 2 });
    }
    return 16;
  },
};
// Strings of up to five bytes, some of them not ASCII, as literals and from
// JSON.parse.
const parsed: string[] = JSON.parse('["pw", "\u00e9", "\u6f22", "\u00e91", "\ud83d", ""]');
const inline: string[] = JSON.parse('["é", "漢", "é1", "éé", "漢1"]');
for (const text of [...parsed, ...inline, "pw", "é", "漢", "é1"]) {
  const label = JSON.stringify(text);
  const asPassword = scryptSync(text, "salt", 16, { N: 16 }).toString("hex");
  const asSalt = scryptSync("password", text, 16, { N: 16 }).toString("hex");
  console.log(label, asPassword, asSalt);
  console.log(label, "password sync:", scryptSync(text, "salt", 16, busy).toString("hex") === asPassword);
  console.log(label, "salt sync:", scryptSync("password", text, 16, busy).toString("hex") === asSalt);
  await new Promise<void>((resolve) => scrypt(text, "salt", 16, busy, (err, key) => {
    console.log(label, "password async:", err, key.toString("hex") === asPassword);
    resolve();
  }));
  await new Promise<void>((resolve) => scrypt("password", text, 16, busy, (err, key) => {
    console.log(label, "salt async:", err, key.toString("hex") === asSalt);
    resolve();
  }));
}

// The order of the checks.
for (const [label, args] of [
  ["password before salt", [1, 1, 16]],
  ["salt before keylen", ["pw", null, 1.5]],
  ["keylen before options", ["pw", "salt", -1, { N: "16" }]],
  ["keylen type", ["pw", "salt", "16"]],
] as [string, any[]][]) {
  for (const run of [() => (scryptSync as any)(...args), () => (scrypt as any)(...args.concat(args.length < 4 ? [{}] : []), () => {})]) {
    try {
      run();
      console.log(label, "ok");
    } catch (e: any) {
      console.log(label, e.name, e.code, e.message);
    }
  }
}

for (const run of [
  (options: any) => scryptSync("pw", salt, 16, options),
  (options: any) => scrypt("pw", salt, 16, options, () => {}),
]) {
  try {
    run({
      get maxmem() {
        throw new RangeError("from the getter");
      },
    });
  } catch (e: any) {
    console.log("getter throws:", e.name, e.message);
  }
}
