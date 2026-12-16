// `execFile` / `execFileSync` with a file name of at most five ASCII bytes:
// a literal or runtime-built short string is an inline value with no string
// header behind its bits, so the file operand must be copied out, not masked.
import { execFile, execFileSync } from "node:child_process";
const S = (s: string): string => s.charAt(0) + s.slice(1);
const literal: string = "echo";

console.log("literal:", JSON.stringify(execFileSync("echo", ["a1"], { encoding: "utf8" })));
console.log("local:", JSON.stringify(execFileSync(literal, ["b2"], { encoding: "utf8" })));
console.log("built:", JSON.stringify(execFileSync(S("echo"), [S("c3")], { encoding: "utf8" })));
execFile("sh", ["-c", "printf abc"], (err, stdout) => {
  console.log("execFile:", err === null, JSON.stringify(stdout));
  execFile(S("echo"), ["d4"], (err2, out2) => console.log("execFile built:", err2 === null, JSON.stringify(out2)));
});
