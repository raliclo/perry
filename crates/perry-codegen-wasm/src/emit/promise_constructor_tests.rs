//! `new Promise(executor)` on the web target, in WASM code and in an async body (JS).

use super::run_web_source;

// A promise built in WASM code (module scope and a plain function) runs its executor
// and is the host's promise, so `.then` and an async body's `await` see its value.
// Expected output is Node's.
#[test]
fn new_promise_in_wasm_code_runs_its_executor() {
    assert_eq!(
        run_web_source(
            r#"
const p = new Promise<number>((r) => setTimeout(() => r(42), 10));
function mk(): Promise<number> {
  return new Promise<number>((resolve) => resolve(5));
}
const bad = new Promise<number>((resolve, reject) => setTimeout(() => reject(new Error("no")), 30));
async function f(): Promise<void> {
  const v = await p;
  console.log("await", typeof v, v);
  console.log("mk", await mk());
  try {
    await bad;
  } catch (e) {
    console.log("rejected", (e as Error).message);
  }
}
p.then((v) => console.log("then", v));
f().then(() => console.log("done"), (e) => console.log("threw " + e.message));
console.log("sync end");
"#
        ),
        "sync end\nthen 42\nawait number 42\nmk 5\nrejected no\ndone"
    );
}
