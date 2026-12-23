// `fs.m = f` (the usual way to mock or wrap a built-in): each form of a call of
// `fs.m` runs `f` with the namespace as `this`, once.
import crypto from "node:crypto";
import fs from "node:fs";
import * as namespace from "node:fs";
import fsp from "node:fs/promises";
import path from "node:path";

const show = (label: string, run: () => any) => {
  try {
    console.log(label, String(run()));
  } catch (error: any) {
    console.log(label, "threw", error.code ?? error.message);
  }
};
const anyFs: any = fs;
const anyCrypto: any = crypto;
const saved = { readFileSync: fs.readFileSync, statSync: fs.statSync, createHash: crypto.createHash };

anyFs.readFileSync = function (...args: any[]) { return `read ${this === fs} ${args.join()}`; };
anyFs.statSync = function (...args: any[]) { return `stat ${this === fs} ${args.join()}`; };
anyFs.promises.readFile = function () { return `promises ${this === fs.promises}`; };
anyCrypto.hkdfSync = function () { return `hkdf ${this === crypto}`; };
anyCrypto.randomUUID = function () { return `uuid ${this === crypto}`; };
anyCrypto.createHash = () => ({ update() { return this; }, digest: () => "digest" });
(path as any).posix.join = function () { return `join ${this === path.posix}`; };

show("call", () => fs.readFileSync("/no/file"));
show("call with options", () => fs.readFileSync("/no/file", "utf8"));
show("other member", () => fs.statSync("/no/file"));
show("computed", () => (fs as any)["readFileSync"]("/no/file"));
show("spread", () => (fs as any).statSync(...["/no/file", 1]));
show("optional receiver", () => (fs as any)?.readFileSync("/no/file"));
show("optional call", () => (fs as any).readFileSync?.("/no/file"));
show("both optional", () => (fs as any)?.["readFileSync"]?.("/no/file"));
show("in a template", () => `${fs.readFileSync("/no/file")}`);
show("alias", () => anyFs.readFileSync("/no/file"));
show("key", () => anyFs[["read", "FileSync"].join("")]("/no/file"));
show("promises", () => fs.promises.readFile("/no/file"));
show("fs/promises", () => fsp.readFile("/no/file"));
show("hkdfSync", () => (crypto as any).hkdfSync("sha256", "a", "b", "c", 4));
show("hkdfSync optional", () => (crypto as any)?.hkdfSync("sha256", "a", "b", "c", 4));
show("randomUUID", () => crypto.randomUUID());
show("hash chain", () => crypto.createHash("md5").update("x").digest("hex"));
show("path.posix", () => path.posix.join("a", "b"));
// A namespace import is a snapshot of the exports.
show("namespace import", () => namespace.readFileSync("/no/file"));
show("not replaced", () => fs.existsSync("/no/file"));

Object.assign(fs, { readFileSync: saved.readFileSync, statSync: saved.statSync });
anyCrypto.createHash = saved.createHash;
show("restored", () => fs.readFileSync("/no/file"));
show("restored stat", () => fs.statSync("/").isDirectory());
show("restored hash", () => crypto.createHash("md5").update("x").digest("hex"));
