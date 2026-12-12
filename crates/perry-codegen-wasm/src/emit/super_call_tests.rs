//! `super.m(args)` on the web target: the arguments travel in the bridge frame, and
//! inert ones share one crossing with the read (`class_super_invoke`).

use super::{run_web_source, run_web_source_then};

// Expected output is Node's.
#[test]
fn super_method_calls_pass_zero_to_four_arguments_and_rest() {
    assert_eq!(
        run_web_source(
            r#"
class A {
  tag = "a";
  z(): string { return "A.z:" + this.tag; }
  one(a: number): number { return a + 1; }
  two(a: number, b: string): string { return a + b; }
  three(a: number, b: number, c: number): number { return a * 100 + b * 10 + c; }
  four(a: any, b: any, c: any, d: any): string { return [a, b, c, d].join("-"); }
  rest(...xs: number[]): string { return xs.length + ":" + xs.join(","); }
}
class B extends A {
  tag = "b";
  z(): string { return "B>" + super.z(); }
  one(a: number): number { return super.one(a) * 2; }
  two(a: number, b: string): string { return super.two(a, b) + "!"; }
  three(a: number, b: number, c: number): number { return super.three(a, b, c) + super.three(1, 2, 3); }
  four(a: any, b: any, c: any, d: any): string { return super.four(a, b, null, undefined) + "|" + super.four(c, d, true, this.tag); }
  rest(...xs: number[]): string { return super.rest(...xs) + "|" + super.rest(0, ...xs) + "|" + super.rest(xs.length); }
}
class C extends B { one(a: number): number { return super.one(a + 1) + 100; } }
const b = new B();
console.log(b.z(), b.one(4), b.two(3, "x"), b.three(4, 5, 6), b.four(1, 2, 3, 4));
console.log(b.rest(), b.rest(7, 8, 9));
console.log(new C().one(1));
"#
        ),
        "B>A.z:b 10 3x! 579 1-2--|3-4-true-b\n0:|1:0|1:0 3:7,8,9|4:0,7,8,9|1:3\n106"
    );
}

// Arguments that run code or read a binding other code can change are evaluated after
// `super.m` is read; a getter on the chain still runs, with the receiver as `this`.
#[test]
fn super_method_call_arguments_run_after_the_read() {
    assert_eq!(
        run_web_source(
            r#"
let state = 0;
const log: string[] = [];
class A {
  get m(): any { state = 1; log.push("get"); return (x: number, y: number) => x + ":" + y; }
  two(a: number, b: number): number { return a * 10 + b; }
  get g(): string { return "g:" + this.k; }
  k = "a";
}
class B extends A {
  k = "b";
  run(): string {
    const r = super.m(state, 2);
    const s = super.two((log.push("a"), 1), (log.push("b"), 2));
    return r + " " + s + " " + log.join(",") + " " + super.g;
  }
}
console.log(new B().run());
"#
        ),
        "1:2 12 get,a,b g:b"
    );
}

// `super.m()` in a static method reaches the parent's static `m`, with the subclass as
// `this`. Expected output is Node's.
#[test]
fn static_super_method_calls_pass_their_arguments() {
    assert_eq!(
        run_web_source(
            r#"
class A { static s(x: number, y: string): string { return "A.s" + x + y + ":" + this.name; } static t(): string { return "A.t"; } }
class B extends A { static s(x: number, y: string): string { return "B>" + super.s(x, y); } static t(): string { return "B>" + super.t(); } }
console.log(B.s(1, "y"), B.t());
"#
        ),
        "B>A.s1y:B B>A.t"
    );
}

// A method stored on a parent class's prototype after the class was defined is the one
// `super.m()` calls, as in JS. Expected output is Node's.
#[test]
fn super_method_call_sees_a_patched_prototype() {
    assert_eq!(
        run_web_source(
            r#"
class A { p(): string { return "orig"; } }
class B extends A { p(): string { return "B>" + super.p(); } q(n: number): string { return super.q(n); } }
const b: any = new B();
const before = b.p();
(A.prototype as any).p = function (): string { return "patched"; };
(A.prototype as any).q = function (this: any, n: number): string { return "added:" + n + ":" + (this === b); };
console.log(before, b.p(), b.q(5));
"#
        ),
        "B>orig B>patched added:5:true"
    );
}

// A super call takes no handle: the handle count after 3000 calls is the one after 3.
#[test]
fn super_method_calls_take_no_handles() {
    let run = |n: u32| {
        run_web_source_then(
            &format!(
                r#"
class A {{ f(x: number): number {{ return x + 1; }} g(x: number, y: number): number {{ return x + y; }} }}
class B extends A {{ f(x: number): number {{ return super.f(x) * 2; }} g(x: number, y: number): number {{ return super.g(x, y + 1); }} }}
const b: A = new B();
let s = 0;
for (let i = 0; i < {n}; i++) s = (s + b.f(i & 1023) + b.g(i, 1)) & 1048575;
console.log(s > 0);
"#
            ),
            "console.log(handleStore.size);",
        )
    };
    let few = run(3);
    let many = run(3000);
    assert!(few.starts_with("true\n"), "{few}");
    assert_eq!(few, many);
}
