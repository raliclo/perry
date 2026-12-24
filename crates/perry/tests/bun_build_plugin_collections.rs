//! The hooks of a `Bun.build` plugin stay the plugin's hooks while an earlier
//! hook or a getter of its options allocates, on the main thread and in a worker.

use std::process::Command;

const SOURCE: &str = r#"
import { build } from "bun";
import { Worker, isMainThread, parentPort } from "node:worker_threads";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const allocate = () => {
  for (let round = 0; round < 3; round++) {
    const rows: any[] = [];
    for (let i = 0; i < 20000; i++) rows.push({ i, s: "x" + i, f: () => i });
  }
};
async function job(name: string) {
  const dir = mkdtempSync(join(tmpdir(), "bun-plugin-"));
  let entry = "";
  for (let i = 0; i < 12; i++) {
    writeFileSync(join(dir, `m${i}.js`), `export const a${i} = ${i};`);
    entry += `import { a${i} } from "./m${i}.js"; console.log(a${i});\n`;
  }
  writeFileSync(join(dir, "entry.js"), entry);
  const text = name + "-".repeat(40);
  const seen = [0, 0, 0];
  const hook = (index: number) => () => {
    allocate();
    if (text === name + "-".repeat(40)) seen[index]++;
    return undefined;
  };
  const plugin = {
    name: "plugin",
    setup(build: any) {
      build.onLoad({ filter: /m\d+\.js$/ }, hook(0));
      build.onLoad({ filter: /m\d+\.js$/ }, hook(1));
      const options = {
        filter: /m\d+\.js$/,
        get namespace() {
          for (let i = 0; i < 10; i++) allocate();
          return "file";
        },
      };
      build.onLoad(options, hook(2));
    },
  };
  const result: any = await build({ entrypoints: [join(dir, "entry.js")], plugins: [plugin] });
  rmSync(dir, { recursive: true });
  return `${name} ${result.success} ${seen}`;
}

if (isMainThread) {
  console.log(await job("main"));
  const worker = new Worker(new URL(import.meta.url));
  worker.on("message", (message: string) => console.log(message));
  worker.on("error", (error: Error) => console.log("error", error.message));
} else {
  parentPort!.postMessage(await job("worker"));
}
"#;

#[test]
fn every_hook_runs_after_an_earlier_one_allocated() {
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("main.ts");
    let binary = dir
        .path()
        .join(format!("main{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&entry, SOURCE).unwrap();
    let compiled = Command::new(env!("CARGO_BIN_EXE_perry"))
        .current_dir(dir.path())
        .args(["compile", "--no-cache"])
        .arg(&entry)
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&compiled.stderr);
    assert!(compiled.status.success(), "compile failed: {stderr}");
    let run = Command::new(binary).output().unwrap();
    let stdout = String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n");
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert_eq!(
        stdout, "main true 12,12,12\nworker true 12,12,12\n",
        "{stderr}"
    );
}
