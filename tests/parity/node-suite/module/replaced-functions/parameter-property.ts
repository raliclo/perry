// Node does not run parameter properties, so the expected output is a file.
import fs from "node:fs";
class Patch { constructor(private tag: string, m: any) { m.existsSync = () => tag; } }
new Patch("patched", fs);
console.log(fs.existsSync("/nope"));
// The same with a default value and a computed member.
class Named { constructor(readonly name = "statSync", public m: any) { m[name] = () => name; } }
new Named("lstatSync", fs);
console.log(fs.lstatSync("/nope"));
