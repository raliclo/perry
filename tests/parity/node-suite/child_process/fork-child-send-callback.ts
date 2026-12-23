// `process.send` in a forked child runs its callback, called as a member and
// from a variable.
import { fork } from "node:child_process";

if (process.argv[2] === "child") {
  const table: any = { done: 0, label: "none" };
  const { send } = process as any;
  process.send!("first", () => {
    table.done += 1;
    table.label = "member";
    send.call(process, "second", null, {}, (error: any) => {
      table.done += 1;
      process.send!([table.done, table.label, error ? 1 : 0], () => process.disconnect!());
    });
  });
} else {
  console.log("parent", typeof process.send);
  const child = fork(process.argv[1], ["child"], { execPath: process.execPath });
  child.on("message", (m: any) => console.log("child", JSON.stringify(m)));
  child.on("exit", (code) => console.log("exit", code));
}
