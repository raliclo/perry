//! #12644: a direct eval of runtime source is no program-wide switch for
//! method calls. Method calls on value receivers (a local array, a local
//! string) keep their direct builtin lowering in a program whose direct eval
//! is reachable; only a method the program itself writes onto a builtin
//! prototype routes through `js_native_call_method_patched_proto`
//! (`lower_call/property_get/patched_proto.rs::guards`).

use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Once;

fn perry_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_perry"))
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize workspace root")
}

fn target_runtime_dir() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| workspace_root().join("target"));
    if cfg!(windows) {
        target.join("x86_64-pc-windows-msvc").join("release")
    } else {
        target.join("release")
    }
}

fn ensure_runtime_archive() {
    static BUILD_RUNTIME: Once = Once::new();
    BUILD_RUNTIME.call_once(|| {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let mut command = Command::new(cargo);
        command.current_dir(workspace_root()).args([
            "build",
            "--release",
            "-p",
            "perry-runtime-static",
            "-p",
            "perry-stdlib-static",
        ]);
        if cfg!(windows) {
            command.arg("--target").arg("x86_64-pc-windows-msvc");
        }
        let build = command.output().expect("build static runtime archives");
        assert!(build.status.success(), "static runtime build failed");
        assert!(
            Command::new("bash")
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../scripts/gc_call_effects/sidecars.sh"
                ))
                .args(["--cargo-profile", "release"])
                .status()
                .is_ok_and(|status| status.success()),
            "scripts/gc_call_effects/sidecars.sh failed"
        );
    });
}

fn assert_success(label: &str, output: &Output) {
    assert!(
        output.status.success(),
        "{label} failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

const SOURCE: &str = r#"
function run(code: string): unknown {
  return eval(code);
}
const words: string[] = ["a", "b", "c"];
let h = 0;
const s = "hello";
for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) >>> 0;
console.log(words.join("-"), h, run(process.argv[2] ?? "1 + 1"));
"#;

#[test]
fn reachable_direct_eval_keeps_value_receiver_calls_direct() {
    ensure_runtime_archive();
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("main.ts"), SOURCE).expect("write entry");
    let binary = dir.path().join("main.bin");
    let compile = Command::new(perry_bin())
        .current_dir(dir.path())
        .arg("compile")
        .arg("main.ts")
        .arg("-o")
        .arg(&binary)
        .arg("--no-cache")
        .arg("--trace")
        .arg("llvm")
        .env("PERRY_NO_AUTO_OPTIMIZE", "1")
        .env("PERRY_RUNTIME_DIR", target_runtime_dir())
        .output()
        .expect("run perry compile");
    assert_success("perry compile", &compile);
    let run = Command::new(&binary)
        .current_dir(dir.path())
        .output()
        .expect("run compiled program");
    assert_success("compiled program", &run);
    assert_eq!(String::from_utf8_lossy(&run.stdout), "a-b-c 99162322 2\n");

    let ir = std::fs::read_to_string(dir.path().join(".perry-trace/llvm/main_ts.ll"))
        .or_else(|_| std::fs::read_to_string(dir.path().join(".perry-trace/llvm/main.ll")))
        .expect("read LLVM IR");
    // The witnesses: both calls are lowered at all, so the absence below is
    // not a tautology.
    assert!(
        ir.contains("call double @js_array_m_join1(")
            && ir.contains("call double @js_string_m_charCodeAt1("),
        "join and charCodeAt must stay direct builtin calls:\n{ir}"
    );
    assert!(
        !ir.contains("call double @js_native_call_method_patched_proto("),
        "a reachable direct eval must not route value-receiver method calls \
         through the patched-prototype entry (#12644):\n{ir}"
    );
}
