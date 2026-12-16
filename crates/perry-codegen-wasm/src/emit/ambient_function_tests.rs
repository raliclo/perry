//! A `declare function` that no `__ffiImports` entry provides names a page global:
//! each call reads it off `globalThis` and calls it as a bare call to that global
//! does in JS. While no such function exists the call is a no-op returning
//! `undefined`, so a native-library declaration still runs in a browser.

use super::{run_web_source_with_dom, STUB_DOM};

const HOST: &str = r#"
globalThis.h0 = function () { return "zero"; };
globalThis.h1 = function (x) { return x + 1; };
globalThis.h2 = function (a, b) { return a + ":" + b; };
globalThis.h3 = function (a, b, c) { return { sum: a + b + c, tag: "o" }; };
globalThis.hcb = function (f, v) { return f(v) * 2; };
globalThis.hthis = function () { "use strict"; return this === undefined ? "undef" : this === globalThis ? "global" : typeof this; };
globalThis.hover = function (x) { return typeof x === "number" ? x * 10 : "s:" + x; };
globalThis.hthrow = function () { throw new TypeError("host boom"); };
globalThis.hnum = 5;
globalThis.hlog = [];
globalThis.hpush = function (s) { hlog.push(s); return 99; };
"#;

fn run_with_host(source: &str) -> String {
    run_web_source_with_dom(source, &format!("{STUB_DOM}{HOST}"), "")
}

// Expected output is Node's.
#[test]
fn ambient_functions_call_page_globals() {
    assert_eq!(
        run_with_host(
            r#"
declare function h0(): string;
declare function h1(x: number): number;
declare function h2(a: number, b: string): string;
declare function h3(a: number, b: number, c: number): { sum: number; tag: string };
declare function hcb(f: (v: number) => number, v: number): number;
declare function hthis(): string;
declare function hover(x: number): number;
declare function hover(x: string): string;
declare function hpush(s: string): void;
const o = h3(1, 2, 3);
const pushed = hpush("p");
console.log([h0(), h1(1), h2(7, "x"), o.sum, o.tag, typeof o, hcb((v) => v + 1, 4), hthis(), hover(2), hover("a"), String(pushed), (globalThis as any).hlog.join()].join(","));
"#
        ),
        "zero,2,7:x,6,o,object,10,undef,20,s:a,undefined,p"
    );
}

// A host throw and a late global are Node's; a missing or non-function global is the no-op.
#[test]
fn a_missing_global_is_a_no_op_and_a_present_one_is_called() {
    assert_eq!(
        run_with_host(
            r#"
declare function hmissing(x: number): number;
declare function hnum(): void;
declare function hthrow(): void;
declare function hlate(x: number): number;
console.log(String(hmissing(1)), String(hnum()));
try { hthrow(); console.log("no throw"); } catch (e: any) { console.log(e instanceof TypeError, e.message); }
(globalThis as any).hlate = (x: number) => x * 3;
console.log(hlate(2));
"#
        ),
        "undefined undefined\ntrue host boom\n6"
    );
}

/// An import the host does provide keeps precedence over a like-named global.
#[test]
fn a_provided_ffi_import_wins_over_the_global() {
    assert_eq!(
        run_web_source_with_dom(
            r#"
declare function h1(x: number): number;
console.log(h1(1));
"#,
            &format!("{STUB_DOM}{HOST}globalThis.__ffiImports = {{ h1: (x) => x + 100 }};"),
            "",
        ),
        "101"
    );
}
