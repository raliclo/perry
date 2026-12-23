// The value read before `fs.m = wrapper` stays the built-in: calling it never
// runs the wrapper.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const anyFs: any = fs;
const log: string[] = [];
const flush = (label: string, value: any) => console.log(label, value, log.splice(0).join(" "));

// Wrappers installed in a loop, the way tracing libraries do it.
for (const name of ["existsSync", "readFileSync", "statSync"]) {
  const original = anyFs[name];
  anyFs[name] = function (this: any, ...args: any[]) {
    log.push(name);
    return original.apply(this, args);
  };
}
const key = "existsSync";
flush("call", fs.existsSync("/no/file"));
flush("alias", anyFs.existsSync("/no/file"));
flush("key", anyFs[key]("/no/file"));
try {
  fs.readFileSync("/no/file");
} catch (error: any) {
  flush("throws", error.code);
}
flush("result", fs.statSync("/").isDirectory());

// Every way to call the saved value.
const join = path.join;
(path as any).join = () => { log.push("join"); return "replaced"; };
flush("plain", join("a", "b"));
flush("apply", join.apply(path, ["a", "b"]));
flush("call", join.call(null, "a", "b"));
flush("bind", join.bind(path, "a")("b"));
flush("Reflect.apply", Reflect.apply(join, path, ["a", "b"]));
flush("callback", ["a", "b"].map((part) => join(part, "c")).join());
flush("replacement", path.join("a", "b"));

// Two wrappers, one over the other.
const platform = os.platform;
(os as any).platform = () => { log.push("inner"); return platform(); };
const inner = os.platform;
(os as any).platform = () => { log.push("outer"); return inner(); };
flush("two wrappers", os.platform() === process.platform);
