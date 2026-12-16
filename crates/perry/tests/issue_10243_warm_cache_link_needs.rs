//! #10243: a module that is an object-cache hit still contributes its link
//! needs. `lib.ts` uses `node:http` (an extension wrapper) and
//! `WebAssembly.instantiate` (the wasm host archive). `a.ts` compiles it cold;
//! `b.ts`, a different entry over the same `--cache-dir`, must reuse the
//! cached `lib.ts` object and still link both libraries and run. Before the
//! fix the second link failed with undefined `js_node_http_*` and
//! `js_webassembly_instantiate` references.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Once;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize workspace root")
}

/// The wasm host archive is linked for every WebAssembly program and perry
/// does not build it while compiling one; build it the way
/// `issue_5234_wasm_esm_import.rs` does, in the same dedicated target dir.
fn wasm_host_target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| workspace_root().join("target"))
        .join("perry-wasm-host-test")
}

fn runtime_dir() -> PathBuf {
    static BUILD_RUNTIME: Once = Once::new();
    BUILD_RUNTIME.call_once(|| {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let build = Command::new(&cargo)
            .current_dir(workspace_root())
            .env("CARGO_TARGET_DIR", wasm_host_target_dir())
            .args([
                "build",
                "-p",
                "perry-runtime-static",
                "-p",
                "perry-stdlib-static",
                "-p",
                "perry-wasm-host",
            ])
            .output()
            .expect("build the static runtime, stdlib and wasm host archives");
        assert!(
            build.status.success(),
            "static runtime build failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&build.stdout),
            String::from_utf8_lossy(&build.stderr)
        );
        assert!(
            Command::new("bash")
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../scripts/gc_call_effects/sidecars.sh"
                ))
                .env("CARGO_TARGET_DIR", wasm_host_target_dir())
                .args(["--cargo-profile", "debug"])
                .status()
                .is_ok_and(|status| status.success()),
            "scripts/gc_call_effects/sidecars.sh failed"
        );
    });
    wasm_host_target_dir().join("debug")
}

const LIB: &str = r#"import * as http from "node:http";
// (module (func (export "add") (param i32 i32) (result i32) local.get 0 local.get 1 i32.add))
const bytes = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 7, 1, 96, 2, 127, 127, 1, 127, 3, 2, 1, 0, 7, 7, 1, 3, 97, 100, 100, 0, 0, 10, 9, 1, 7, 0, 32, 0, 32, 1, 106, 11]);
export async function add(a: number, b: number): Promise<number> {
  const { instance } = await WebAssembly.instantiate(bytes);
  return (instance.exports as any).add(a, b);
}
export function serverKind(): string {
  const server = http.createServer(() => {});
  const kind = typeof server.closeAllConnections;
  server.close();
  return kind;
}
"#;

fn entry(tag: &str, a: u32, b: u32) -> String {
    format!(
        "import {{ add, serverKind }} from \"./lib\";\n\
         add({a}, {b}).then((v) => console.log(\"{tag}\", v, serverKind()));\n"
    )
}

/// Compile `entry` against the project's cache and return the compile JSON.
fn compile(project: &Path, entry: &str, output: &str) -> serde_json::Value {
    let out = Command::new(env!("CARGO_BIN_EXE_perry"))
        .current_dir(project)
        .args(["--format", "json", "compile", entry, "-o", output])
        .arg("--cache-dir")
        .arg(project.join("cache"))
        .env("PERRY_NO_AUTO_OPTIMIZE", "1")
        .env("PERRY_DISABLE_BUILD_CACHE", "1")
        .env("PERRY_RUNTIME_DIR", runtime_dir())
        .env("PERRY_WORKSPACE_ROOT", workspace_root())
        .env_remove("PERRY_NO_CACHE")
        .env_remove("PERRY_OBJECT_CACHE_BUILD_ID")
        .env_remove("PERRY_EXTRA_LINK_ARGS")
        .env_remove("PERRY_FORCE_WELL_KNOWN")
        .output()
        .expect("run perry compile");
    assert!(
        out.status.success(),
        "compile {entry} failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout
        .lines()
        .rev()
        .find(|line| line.trim_start().starts_with('{'))
        .expect("compile JSON");
    serde_json::from_str(line).expect("parse compile JSON")
}

fn run(project: &Path, output: &str) -> String {
    let run = Command::new(project.join(output))
        .output()
        .expect("run fixture");
    assert!(run.status.success(), "{output} failed: {run:?}");
    String::from_utf8_lossy(&run.stdout).into_owned()
}

#[test]
fn second_entry_over_warm_cache_links_cached_modules_needs() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path();
    std::fs::write(
        project.join("package.json"),
        "{\"name\":\"warm-cache-link-needs\"}\n",
    )
    .unwrap();
    std::fs::write(project.join("lib.ts"), LIB).unwrap();
    std::fs::write(project.join("a.ts"), entry("A", 1, 2)).unwrap();
    std::fs::write(project.join("b.ts"), entry("B", 40, 2)).unwrap();

    let cold = compile(project, "a.ts", "a_bin");
    assert_eq!(cold["codegen_cache"]["hits"], 0, "{cold}");
    assert_eq!(run(project, "a_bin"), "A 3 function\n");

    let warm = compile(project, "b.ts", "b_bin");
    // The precondition the issue is about: lib.ts is a cache hit and only
    // the new entry is compiled.
    assert_eq!(warm["codegen_cache"]["misses"], 1, "{warm}");
    assert!(
        warm["codegen_cache"]["hits"].as_u64().unwrap_or(0) >= 1,
        "lib.ts must be an object-cache hit: {warm}"
    );
    assert_eq!(run(project, "b_bin"), "B 42 function\n");
}
