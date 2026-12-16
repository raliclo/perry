//! `%`, `**` and `Math.*` on the web target: numbers stay in wasm, any other operand takes
//! the bridge.

use super::{run_web_source, run_web_source_then};
use std::process::Command;

/// What Node prints for `source`, run as TypeScript.
fn run_node(source: &str) -> String {
    let path = std::env::temp_dir().join(format!(
        "perry-web-number-ops-{}-{:?}.ts",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::write(&path, source).unwrap();
    let result = Command::new("node")
        .arg(&path)
        .output()
        .expect("Node is required");
    let _ = std::fs::remove_file(&path);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap().trim().to_string()
}

// Every pair of numbers from the list, through `%` and `**`, and each value through the
// Math functions: signs, -0, NaN, the infinities, fractions, int32 bounds and values past
// 2^53.
const NUMBER_CASES: &str = r#"
function id(v: any): any { return v; }
const fmt = (v: any): string => (Object.is(v, -0) ? "-0" : String(v));
const xs: any[] = id([5, -5, 5.5, -5.5, 0, -0, 1, -1, 3, 0.1, 2147483647, -2147483648, 4294967296, 9007199254740993, 1e300, -1e-300, NaN, Infinity, -Infinity]);
const mods: string[] = [];
const pows: string[] = [];
for (let i = 0; i < xs.length; i++) {
  for (let j = 0; j < xs.length; j++) {
    const a: number = xs[i];
    const b: number = xs[j];
    mods.push(fmt(a % b));
    pows.push(fmt(a ** b));
  }
}
console.log(mods.join(" "));
console.log(pows.join(" "));
const ms: string[] = [];
const rs: any[] = id([0.5, -0.5, 1.5, -1.5, 2.5, -2.5, 0.49999999999999994, -0.49999999999999994, 4503599627370495.5, -4503599627370495.5, 4503599627370497, 0.4, -0.4, -0.6, 0, -0, NaN, Infinity, -Infinity, 1e300, 3.7, -3.7, 0.1]);
for (let i = 0; i < rs.length; i++) {
  const x: number = rs[i];
  ms.push([Math.round(x), Math.trunc(x), Math.sign(x), Math.fround(x), Math.sin(x), Math.cos(x), Math.tan(x), Math.atan(x), Math.exp(x), Math.expm1(x), Math.log(x), Math.log2(x), Math.log10(x), Math.log1p(x), Math.cbrt(x), Math.sinh(x), Math.cosh(x), Math.tanh(x), Math.asinh(x), Math.clz32(x), Math.asin(x), Math.acos(x), Math.acosh(x), Math.atanh(x), Math.atan2(x, 2), Math.hypot(x, 3), Math.imul(x, 3), Math.pow(x, 2)].map(fmt).join(","));
}
console.log(ms.join(" "));
"#;

#[test]
fn number_mod_pow_and_math_match_node() {
    assert_eq!(run_web_source(NUMBER_CASES), run_node(NUMBER_CASES));
}

// Strings, booleans, null and undefined convert with ToNumber as in JS. Expected
// output is Node's.
#[test]
fn non_number_operands_keep_js_semantics() {
    assert_eq!(
        run_web_source(
            r#"
function id(v: any): any { return v; }
const fmt = (v: any): string => (Object.is(v, -0) ? "-0" : String(v));
const s7: any = id("7");
const nul: any = id(null);
const tru: any = id(true);
const und: any = id(undefined);
console.log([s7 % 3, 7 % s7, tru % 2, nul % 5, und % 2, s7 ** 2, nul ** 0, tru ** und].map(fmt).join(" "));
console.log([Math.round(id("2.5")), Math.round(nul), Math.trunc(id("-4.7")), Math.sign(id("-3")), Math.sin(id("0")), Math.pow(s7, 2), Math.atan2(tru, nul), Math.fround(id("5.5")), Math.clz32(tru), Math.imul(s7, s7), Math.hypot(s7, id("24"))].map(fmt).join(" "));
"#
        ),
        "1 0 1 0 NaN 49 1 NaN\n3 0 -4 -1 0 49 1.5707963267948966 5.5 31 49 25"
    );
}

// Two numbers never reach the `mem_call` bridge for these operators. The timer fires
// after the test has wrapped the bridge entries.
const RUN: &str = r#"
function run(a: number, b: number): string {
  return [a % b, a ** b, Math.pow(a, b), Math.round(a / b), Math.trunc(a / b), Math.sign(a), Math.fround(a / b),
   Math.sin(a), Math.cos(a), Math.tan(a), Math.asin(1 / a), Math.acos(1 / a), Math.atan(a), Math.atan2(a, b),
   Math.sinh(a), Math.cosh(a), Math.tanh(a), Math.asinh(a), Math.acosh(a), Math.atanh(1 / a), Math.exp(a),
   Math.expm1(a), Math.log(a), Math.log2(a), Math.log10(a), Math.log1p(a), Math.cbrt(a), Math.clz32(a),
   Math.hypot(a, b), Math.imul(a, b), (a + 0.5) % b].join(",");
}
setTimeout(() => console.log(run(7, 3)), 0);
"#;

#[test]
fn number_operands_do_not_use_the_bridge() {
    let out = run_web_source_then(
        RUN,
        r#"
const seen = [];
for (const name of Object.keys(__memDispatch)) {
  if (name !== "js_mod" && !name.startsWith("math_")) continue;
  const bridge = __memDispatch[name];
  __memDispatch[name] = (...args) => { seen.push(name); return bridge(...args); };
}
// The id-indexed dispatch cache was built at boot; rebuild it so it calls the wrappers.
if (typeof __buildMemDispatchCache === "function") __buildMemDispatchCache();
setTimeout(() => console.log(seen.join(",") || "no bridge"), 10);
"#,
    );
    assert_eq!(out, format!("{}\nno bridge", run_node(RUN)));
}
