// A forked child that keeps the IPC members of `process` in variables sees them.
import { fork } from "node:child_process";

if (process.argv[2] === "child") {
  const { disconnect, channel } = process as any;
  const { send, connected } = process as any;
  const seen = [disconnect ? 1 : 0, channel ? 1 : 0, send ? 1 : 0, connected ? 1 : 0];
  process.send!(seen);
  if (disconnect) disconnect.call(process);
  else process.exit(3);
} else {
  const { disconnect, channel } = process as any;
  console.log("parent", disconnect ? 1 : 0, channel ? 1 : 0);
  const child = fork(process.argv[1], ["child"], { execPath: process.execPath });
  child.on("message", (seen: any) => console.log("child", seen.join(" ")));
  child.on("exit", (code) => console.log("exit", code));
}
