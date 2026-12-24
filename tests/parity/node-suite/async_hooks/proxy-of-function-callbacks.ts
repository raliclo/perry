// A Proxy of a function is accepted wherever a callback is, and the later call
// runs its `apply` trap (#17707).
import { AsyncLocalStorage, AsyncResource } from "node:async_hooks";
import * as cp from "node:child_process";
import * as crypto from "node:crypto";
import * as dns from "node:dns";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import * as zlib from "node:zlib";

const dir = fs.mkdtempSync(path.join(os.tmpdir(), "perry-17707-"));
const file = path.join(dir, "file");
fs.writeFileSync(file, "abc");
const fd = fs.openSync(file, "r+");
const opened = fs.opendirSync("/");
const { privateKey, publicKey } = crypto.generateKeyPairSync("ec", { namedCurve: "P-256" });
const signature = crypto.sign("sha256", Buffer.from("m"), privateKey);

const calls: Record<string, (cb: any) => any> = {
  "fs.stat": (cb) => fs.stat("/", cb),
  "fs.stat options": (cb) => fs.stat("/", { bigint: true }, cb),
  "fs.fstat": (cb) => fs.fstat(fd, cb),
  "fs.access": (cb) => fs.access(file, cb),
  "fs.exists": (cb) => fs.exists(file, cb),
  "fs.readFile": (cb) => fs.readFile(file, cb),
  "fs.readFile encoding": (cb) => fs.readFile(file, "utf8", cb),
  "fs.writeFile": (cb) => fs.writeFile(path.join(dir, "w"), "x", cb),
  "fs.appendFile": (cb) => fs.appendFile(path.join(dir, "w"), "x", cb),
  "fs.read": (cb) => fs.read(fd, Buffer.alloc(2), 0, 2, 0, cb),
  "fs.write": (cb) => fs.write(fd, "x", cb),
  "fs.readdir": (cb) => fs.readdir(dir, cb),
  "fs.mkdir": (cb) => fs.mkdir(path.join(dir, "sub"), cb),
  "fs.unlink error": (cb) => fs.unlink(path.join(dir, "none"), cb),
  "fs.realpath": (cb) => fs.realpath("/", cb),
  "process.nextTick": (cb) => process.nextTick(cb),
  "process.nextTick args": (cb) => process.nextTick(cb, 1, 2),
  "queueMicrotask": (cb) => queueMicrotask(cb),
  "setTimeout": (cb) => setTimeout(cb, 1),
  "setTimeout args": (cb) => setTimeout(cb, 1, 7),
  "setImmediate": (cb) => setImmediate(cb),
  "crypto.generatePrime": (cb) => crypto.generatePrime(32, cb),
  "crypto.checkPrime": (cb) => crypto.checkPrime(7n, {}, cb),
  "crypto.randomBytes": (cb) => crypto.randomBytes(4, cb),
  "crypto.randomInt": (cb) => crypto.randomInt(0, 5, cb),
  "crypto.pbkdf2": (cb) => crypto.pbkdf2("a", "b", 1, 8, "sha256", cb),
  "crypto.scrypt": (cb) => crypto.scrypt("a", "b", 8, { N: 16 }, cb),
  "crypto.hkdf": (cb) => crypto.hkdf("sha256", "a", "b", "c", 8, cb),
  "crypto.sign": (cb) => (crypto as any).sign("sha256", Buffer.from("m"), privateKey, cb),
  "crypto.verify": (cb) => (crypto as any).verify("sha256", Buffer.from("m"), publicKey, signature, cb),
  "crypto.generateKey": (cb) => crypto.generateKey("hmac", { length: 64 }, cb),
  "crypto.generateKeyPair": (cb) => crypto.generateKeyPair("ec", { namedCurve: "P-256" }, cb),
  "dns.lookup": (cb) => dns.lookup("127.0.0.1", cb),
  "zlib.gzip": (cb) => zlib.gzip("a", cb),
  "zlib.gzip options": (cb) => zlib.gzip("a", { level: 1 }, cb),
  "child_process.exec": (cb) => cp.exec("true", cb),
  "child_process.execFile": (cb) => cp.execFile("true", [], cb),
  "AsyncLocalStorage.run": (cb) => new AsyncLocalStorage().run(1, cb, 5),
  "AsyncResource.runInAsyncScope": (cb) => new AsyncResource("X").runInAsyncScope(cb, undefined, 5),
  "AsyncResource.bind": (cb) => new AsyncResource("X").bind(cb)(5),
  "process.once": (cb) => { process.once("probe" as any, cb); (process as any).emit("probe", 5); },
  "Dir.read": (cb) => opened.read(cb),
};
const show = (args: any[]) => args.map((a) => (a == null ? "none" : a instanceof Error ? (a as any).code : typeof a)).join(",");

for (const [name, call] of Object.entries(calls)) {
  const through = await new Promise((resolve) => call(new Proxy(function (...args: any[]) { resolve(show(args)); }, {})));
  const trap = await new Promise((resolve) => call(new Proxy(function () {}, { apply(_target, _self, args) { resolve(show(args)); } })));
  console.log(name, "|", through, "|", trap);
}

// The listener is found again by its identity.
const listener: any = new Proxy(() => console.log("listener"), {});
process.on("probe" as any, listener);
console.log(process.listenerCount("probe" as any), process.listeners("probe" as any)[0] === listener);
process.off("probe" as any, listener);
console.log(process.listenerCount("probe" as any));

// A Proxy of an object is not a callback.
for (const [name, call] of [["stat", (cb: any) => fs.stat("/", cb)], ["nextTick", (cb: any) => process.nextTick(cb)], ["generatePrime", (cb: any) => crypto.generatePrime(32, {}, cb)], ["gzip", (cb: any) => zlib.gzip("a", {}, cb)]] as const) {
  try { call(new Proxy({}, {})); console.log(name, "accepted"); } catch (e: any) { console.log(name, e.name, e.code); }
}
fs.closeSync(fd);
opened.closeSync();
fs.rmSync(dir, { recursive: true });
