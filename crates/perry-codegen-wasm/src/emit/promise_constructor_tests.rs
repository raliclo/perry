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

// A promise built in an async body calls the executor with the host's resolve and
// reject, synchronously, as in WASM code. Expected output is Node's.
#[test]
fn new_promise_in_async_body_runs_its_executor() {
    assert_eq!(
        run_web_source(
            r#"
async function f(): Promise<void> {
  console.log("f start");
  const p = new Promise<number>((r) => setTimeout(() => r(42), 10));
  console.log("resolved", typeof (await p), await p);
  const q = new Promise<number>((resolve, reject) => setTimeout(() => reject(new Error("boom")), 5));
  try {
    await q;
    console.log("not reached");
  } catch (e) {
    console.log("rejected", (e as Error).message);
  }
  let ran = false;
  const s = new Promise<string>((resolve) => { ran = true; resolve("sync"); });
  console.log("ran", ran, await s);
}
f().then(() => console.log("done"), (e) => console.log("threw " + e.message));
console.log("sync end");
"#
        ),
        "f start\nsync end\nresolved number 42\nrejected boom\nran true sync\ndone"
    );
}
