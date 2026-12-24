// The `this` of a native completion callback: undefined where Node calls the
// callback from JS, an object where it calls it on its request object (#17706).
import * as crypto from "node:crypto";
import * as dns from "node:dns";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";

const dir = fs.mkdtempSync(path.join(os.tmpdir(), "perry-17706-"));
const file = path.join(dir, "file");
fs.writeFileSync(file, "abc");
const fd = fs.openSync(file, "r+");
const key = Buffer.alloc(16);

const calls: Record<string, (cb: any) => any> = {
  "fs.stat": (cb) => fs.stat("/", cb),
  "fs.stat error": (cb) => fs.stat(path.join(dir, "none"), cb),
  "fs.lstat": (cb) => fs.lstat("/", cb),
  "fs.fstat": (cb) => fs.fstat(fd, cb),
  "fs.access": (cb) => fs.access(file, cb),
  "fs.exists": (cb) => fs.exists(file, cb),
  "fs.readdir": (cb) => fs.readdir(dir, cb),
  "fs.open": (cb) => fs.open(path.join(dir, "none"), "r", cb),
  "fs.read": (cb) => fs.read(fd, Buffer.alloc(2), 0, 2, 0, cb),
  "fs.write": (cb) => fs.write(fd, "x", cb),
  "fs.mkdir": (cb) => fs.mkdir(path.join(dir, "sub"), cb),
  "fs.copyFile": (cb) => fs.copyFile(file, path.join(dir, "copy"), cb),
  "fs.unlink": (cb) => fs.unlink(path.join(dir, "copy"), cb),
  "fs.readFile": (cb) => fs.readFile(file, cb),
  "fs.readFile error": (cb) => fs.readFile(path.join(dir, "none"), cb),
  "fs.writeFile": (cb) => fs.writeFile(path.join(dir, "w"), "x", cb),
  "fs.writeFile error": (cb) => fs.writeFile(path.join(dir, "none", "w"), "x", cb),
  "fs.appendFile": (cb) => fs.appendFile(path.join(dir, "w"), "x", cb),
  "crypto.generatePrime": (cb) => crypto.generatePrime(32, {}, cb),
  "crypto.randomInt": (cb) => crypto.randomInt(0, 5, cb),
  "crypto.checkPrime": (cb) => crypto.checkPrime(7n, cb),
  "crypto.randomBytes": (cb) => crypto.randomBytes(4, cb),
  "crypto.pbkdf2": (cb) => crypto.pbkdf2("a", "b", 1, 8, "sha256", cb),
  "crypto.scrypt": (cb) => crypto.scrypt("a", "b", 8, { N: 16 }, cb),
  "crypto.hkdf": (cb) => crypto.hkdf("sha256", key, "b", "c", 8, cb),
  "crypto.generateKey": (cb) => crypto.generateKey("hmac", { length: 64 }, cb),
  "dns.lookup address": (cb) => dns.lookup("127.0.0.1", cb),
  "dns.lookup name": (cb) => dns.lookup("localhost", cb),
};

for (const [name, call] of Object.entries(calls)) {
  const receiver = await new Promise((resolve) => call(function (this: any) { resolve(this === undefined ? "undefined" : typeof this); }));
  console.log(name, receiver);
}
fs.closeSync(fd);
fs.rmSync(dir, { recursive: true });
