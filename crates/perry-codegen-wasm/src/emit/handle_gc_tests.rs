//! The handle collector (#16588): a handle no raw id can name is dropped at the next
//! macrotask, and every handle a raw id can still name survives with its object.

use super::{run_web_source_then, run_web_source_with_dom, run_web_ui_source_then};

/// A stub DOM, and `hostDelay(ms)`: a host promise an async body can wait a macrotask on.
const HOST_DELAY_DOM: &str = r#"
const stub = {appendChild() {}, style: {}};
globalThis.document = {createElement: () => ({...stub}), getElementById: () => null, head: stub, body: stub};
globalThis.hostDelay = (ms) => new Promise((r) => setTimeout(() => r(ms), ms));
"#;

/// `check` runs 20 ms after the program sets `globalThis.finished`, once the collection
/// its last allocations queued has run.
fn after(check: &str) -> String {
    format!(
        "const afterProgram = (f) => {{ const t = setInterval(() => {{ if (globalThis.finished) {{ clearInterval(t); setTimeout(f, 20); }} }}, 5); }};\n{check}"
    )
}

// Ten rounds, one timer each, of 20k short-lived objects. Without collection every handle
// stays in the store: the heap grows without bound, and once a page has made 2^24
// handles V8's Map limit makes the next allocation throw. After the rounds the store
// holds about what the program still names.
#[test]
fn churned_objects_leave_the_handle_store() {
    let out = run_web_source_then(
        r#"
const kept: any[] = [];
function churn(n: number): number {
  let s = 0;
  for (let i = 0; i < n; i++) { const o: any = { a: i, c: [i] }; s += o.a + o.c[0]; }
  return s;
}
let round = 0;
function step() {
  churn(10000);
  kept.push({ round });
  round++;
  if (round < 10) setTimeout(step, 1);
  else setTimeout(() => { console.log("done " + kept.length + " " + kept[9].round); (globalThis as any).finished = true; }, 20);
}
setTimeout(step, 1);
"#,
        &after(
            r#"
afterProgram(() => console.log("bounded " + (handleStore.size < 20000) + " " + (nextHandleId > 100000)));
"#,
        ),
    );
    assert_eq!(out, "done 10 9\nbounded true true");
}

// Objects reached only through a global array, a Map, a closure's captures, a host
// object, a WeakMap key, a promise, or the locals of an async body suspended while a
// collection is queued keep their values and identity across several collections.
#[test]
fn reachable_handles_survive_collections() {
    let out = run_web_source_with_dom(
        r#"
const arr: any[] = [];
const map = new Map<string, any>();
const weak = new WeakMap<object, string>();
const key = { k: 1 };
weak.set(key, "w");
function make(i: number) {
  const o = { i, inner: [i, i + 1] };
  return () => o.i + o.inner[1];
}
function makeCounter() {
  let n = 0;
  return () => { n++; return n; };
}
const counter = makeCounter();
const fns: Array<() => number> = [];
for (let i = 0; i < 50; i++) {
  const o = { v: i, tag: "t" + i };
  arr.push(o);
  map.set("k" + i, o);
  fns.push(make(i));
}
(globalThis as any).hostHeld = { obj: { deep: { x: 7 } }, fn: make(100) };
const promised = Promise.resolve({ p: 5 });
async function slow(): Promise<number> {
  const local = { s: 11, list: [1, 2, 3] };
  churn(20000);
  await (globalThis as any).hostDelay(150);
  return local.s + local.list[2];
}
function churn(n: number): number {
  let s = 0;
  for (let i = 0; i < n; i++) { const o: any = { a: i, c: [i] }; s += o.a + o.c[0]; }
  return s;
}
counter();
let rounds = 0;
function step() {
  churn(10000);
  if (++rounds < 6) { setTimeout(step, 1); return; }
  setTimeout(() => {
    let ok = true;
    for (let i = 0; i < 50; i++) {
      if (arr[i].v !== i || arr[i].tag !== "t" + i) ok = false;
      if (map.get("k" + i) !== arr[i]) ok = false;
      if (fns[i]() !== 2 * i + 1) ok = false;
    }
    const held = (globalThis as any).hostHeld;
    console.log("values " + ok + " " + held.obj.deep.x + " " + held.fn() + " " + weak.get(key) + " " + counter());
    (globalThis as any).finished = true;
  }, 5);
}
slow().then((v) => { console.log("async " + v); setTimeout(step, 1); });
promised.then((v: any) => console.log("promise " + v.p));
"#,
        HOST_DELAY_DOM,
        &after(
            r#"
afterProgram(() => console.log("collected " + (handleStore.size < 30000)));
"#,
        ),
    );
    assert_eq!(
        out,
        "promise 5\nasync 14\nvalues true 7 201 w 2\ncollected true"
    );
}

// A widget's callback lives only on a DOM element; what it captures survives a
// collection, and the click still runs it.
#[test]
fn a_widget_callback_survives_a_collection() {
    let out = run_web_ui_source_then(
        r#"
import { Button } from "perry/ui";
function churn(n: number): number {
  let s = 0;
  for (let i = 0; i < n; i++) { const o: any = { a: i, c: [i] }; s += o.a + o.c[0]; }
  return s;
}
function build() {
  const state = { clicks: 0, label: "go" };
  return Button(state.label, () => { state.clicks++; console.log("clicked " + state.label + " " + state.clicks); });
}
build();
let rounds = 0;
function step() { churn(10000); if (++rounds < 4) setTimeout(step, 1); else (globalThis as any).finished = true; }
setTimeout(step, 1);
"#,
        &after(
            r#"
afterProgram(() => {
  const btn = [...uiHandles.values()].find(e => e.tagName === "BUTTON");
  btn.dispatch("click");
  btn.dispatch("click");
  console.log("small " + (handleStore.size < 20000));
});
"#,
        ),
    );
    assert_eq!(out, "clicked go 1\nclicked go 2\nsmall true");
}

// Strings share the handles' lifetime model: each one that crosses into WASM takes a
// string-table slot. Churned strings leave the table; a string a global, a closure's
// captures, an object, a Map or a suspended async body still names keeps its text.
// The program makes about 140k strings: dead ids are reused, so the table stays short,
// and it has no holes, since a sparse table turns into a slow dictionary in V8.
#[test]
fn churned_strings_leave_the_string_table_and_named_ones_survive() {
    let out = run_web_source_with_dom(
        r#"
let saved = "keep-" + String(42);
const holder: any = { text: "obj-" + String(7) };
const map = new Map<string, string>();
map.set("k-" + String(1), "v-" + String(1));
function remember(s: string) { return () => s + "!"; }
const said = remember("cap-" + String(3));
function churn(n: number): number {
  let total = 0;
  for (let i = 0; i < n; i++) { const s = "s" + String(i); total += s.length; }
  return total;
}
async function later(): Promise<string> {
  const mine = "async-" + String(5);
  churn(20000);
  await (globalThis as any).hostDelay(100);
  return mine;
}
let rounds = 0;
function step() {
  churn(10000);
  if (++rounds < 6) { setTimeout(step, 1); return; }
  setTimeout(() => {
    console.log(saved + " " + holder.text + " " + map.get("k-1") + " " + said());
    (globalThis as any).finished = true;
  }, 5);
}
later().then((v) => { console.log(v); setTimeout(step, 1); });
"#,
        HOST_DELAY_DOM,
        &after(
            r#"
afterProgram(() => console.log("strings " + (stringTable.filter((s) => s !== undefined).length < 20000) + " " + (stringTable.length < 70000) + " " + (Object.keys(stringTable).length === stringTable.length)));
"#,
        ),
    );
    assert_eq!(
        out,
        "async-5\nkeep-42 obj-7 v-1 cap-3!\nstrings true true true"
    );
}
