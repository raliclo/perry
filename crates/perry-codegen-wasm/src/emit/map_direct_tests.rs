//! Map `get` / `set` / `has` / `delete` / `size` on a receiver that is statically a Map
//! (`map_get` … `map_size`, `__mapMethod` in the runtime). Expected output is Node's.

use super::{run_web_source, run_web_source_then};

// SameValueZero keys (NaN, -0 and +0 are one key each), object keys by identity, `set`
// returning the map for chaining, `delete` answering whether the entry was there, and
// insertion order after mixed operations.
#[test]
fn map_methods_on_a_map_binding_match_node() {
    assert_eq!(
        run_web_source(
            r#"
function keys(): string {
  const m = new Map();
  m.set(NaN, "nan");
  m.set(-0, "zero");
  m.set(0, "again");
  const a = {};
  const b = {};
  m.set(a, "a");
  m.set(b, "b");
  const parts: string[] = [];
  for (const k of m.keys()) parts.push(typeof k === "number" ? (Object.is(k, -0) ? "-0" : String(k)) : "obj");
  return [m.get(NaN), m.get(0), m.get(-0), m.has(NaN), m.size, m.get(a), m.get(b), m.get({}), m.has({}), parts.join(",")].join(" ");
}
function chain(): string {
  const m = new Map<number, string>();
  const r = m.set(1, "a").set(2, "b");
  return (r === m) + " " + m.size + " " + m.get(2);
}
function order(): string {
  const m = new Map<string, number>();
  m.set("a", 1); m.set("b", 2); m.set("c", 3);
  const d1 = m.delete("b");
  const d2 = m.delete("b");
  m.set("b", 4); m.set("a", 5);
  let s = "";
  for (const k of m.keys()) s += k + m.get(k);
  return s + " " + d1 + " " + d2 + " " + m.has("b") + " " + m.get("zz");
}
console.log(keys());
console.log(chain());
console.log(order());
"#
        ),
        "nan again again true 4 a b  false NaN,0,obj,obj\ntrue 2 b\na5c3b4 true false true undefined"
    );
}

// A subclass that overrides `set`/`get` still runs the override through a receiver typed
// Map; a Map passed through `any` and a non-Map receiver keep the method call; a throwing
// override reaches the `catch` in the same function and in a caller; an `if` on an
// override's non-boolean `has` result tests its truthiness.
#[test]
fn map_methods_keep_overrides_any_receivers_and_exceptions() {
    assert_eq!(
        run_web_source(
            r#"
const log: string[] = [];
class Logged extends Map<string, number> {
  set(k: string, v: number) { log.push("set " + k); return super.set(k, v * 10); }
  get(k: string) { log.push("get " + k); return super.get(k); }
}
class Thrower extends Map<string, number> {
  has(k: string): boolean { throw new Error("no " + k); }
}
function overridden(): string {
  const l = new Logged();
  const m: Map<string, number> = l;
  m.set("a", 1).set("b", 2);
  return m.get("a") + " " + m.has("b") + " " + m.size + " " + log.join(",");
}
function viaAny(x: any): string {
  return x.get("k") + " " + x.has("k") + " " + x.size;
}
function probe(m: Map<string, number>, k: string): boolean {
  return m.has(k);
}
function thrown(): string {
  const t: Map<string, number> = new Thrower();
  let r = "";
  try { t.has("x"); r += "missed"; } catch (e) { r += "caught " + (e as Error).message; }
  try { probe(t, "y"); r += " missed"; } catch (e) { r += ", " + (e as Error).message; }
  return r;
}
class Odd extends Map<string, number> {
  has(k: string): boolean { return (k === "a" ? "yes" : 0) as any; }
}
function tests(m: Map<string, number>): string {
  let r = "";
  if (m.has("a")) r += "A";
  if (m.has("b")) r += "B";
  const own = new Map<string, number>();
  own.set("b", 1);
  if (own.has("b")) r += "b";
  if (own.has("a")) r += "a";
  return r;
}
const plain = new Map<string, number>();
plain.set("k", 7);
console.log(overridden());
console.log(viaAny(plain) + " | " + viaAny(new Logged()));
console.log(thrown());
console.log(tests(new Odd()) + " " + tests(plain));
"#
        ),
        "10 true 2 set a,set b,get a\n7 true 1 | undefined false 0\ncaught no x, no y\nAb b"
    );
}

// Pin: on a `const` initialized with `new Map`, each call goes through `map_call` and the
// `size` read through `map_size` (the generic path reaches neither).
#[test]
fn map_binding_calls_take_the_map_bridges() {
    assert_eq!(
        run_web_source_then(
            r#"
function work(): number {
  const m = new Map<number, number>();
  let s = 0;
  for (let i = 0; i < 4; i++) { m.set(i, i * 2); if (m.has(i)) s += m.get(i) as number; m.delete(i - 1); }
  return s + m.size;
}
setTimeout(() => console.log(work() + " " + (globalThis as any).mapBridges), 0);
"#,
            r#"
globalThis.mapBridges = 0;
const method = __mapMethod;
__mapMethod = (...args) => { globalThis.mapBridges++; return method(...args); };
const size = __memDispatch.map_size;
__memDispatch.map_size = (m) => { globalThis.mapBridges++; return size(m); };
// The id-indexed dispatch cache was built at boot; rebuild it so it calls the wrapper.
if (typeof __buildMemDispatchCache === "function") __buildMemDispatchCache();
"#
        ),
        "13 17"
    );
}
