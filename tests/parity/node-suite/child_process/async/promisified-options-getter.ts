// promisify(exec) and promisify(execFile) read `encoding` after getters of the
// options object have made enough garbage to move that object.
import { exec, execFile } from "node:child_process";
import { promisify } from "node:util";

let garbage: unknown[] = [];
const churn = () => {
  for (let round = 0; round < 60; round++) {
    garbage = [];
    for (let i = 0; i < 20000; i++) garbage.push({ i, s: "x" + i });
  }
};
const options = (): any => ({
  get cwd() { churn(); return "/"; },
  get timeout() { churn(); return 60000; },
  encoding: "buffer",
});
const a: any = await promisify(exec)("pwd", options());
console.log("exec", Buffer.isBuffer(a.stdout), String(a.stdout).trim());
const b: any = await promisify(execFile)("/bin/pwd", [], options());
console.log("execFile", Buffer.isBuffer(b.stdout), String(b.stdout).trim());
