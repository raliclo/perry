// fs.watch and a child process share the event loop's kqueue with the sockets: they must work with `pollfast` too.
"use strict";
const fs = require("node:fs"), os = require("node:os"), path = require("node:path"), { spawn } = require("node:child_process");
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "w-"));
let seen = false;
const watcher = fs.watch(dir, () => {
  if (seen || !fs.existsSync(path.join(dir, "a"))) return;
  seen = true; console.log("watched"); watcher.close(); fs.rmSync(dir, { recursive: true });
  const child = spawn("sh", ["-c", "echo hi; exit 3"]);
  child.stdout.on("data", (text) => console.log("child", String(text).trim()));
  child.on("close", (code) => console.log("exit", code));
});
setTimeout(() => fs.writeFileSync(path.join(dir, "a"), "1"), 500);
