//! `super(...)` in a standalone constructor calls a parent body that may
//! record frames, and inlines one that cannot (#17255).
use crate::{compile_module, CompileOptions};

fn ir(source: &str) -> String {
    let ast = perry_parser::parse_typescript(source, "sf.ts").unwrap();
    let module = perry_hir::lower_module(&ast, "sf", "sf.ts").unwrap();
    crate::proto_constants::with_test_census(perry_hir::ProtoCensus::default(), || {
        let options = CompileOptions {
            emit_ir_only: true,
            ..Default::default()
        };
        String::from_utf8(compile_module(&module, options).unwrap()).unwrap()
    })
}

fn body<'a>(ir: &'a str, symbol: &str) -> &'a str {
    let head = ir
        .lines()
        .find(|line| line.starts_with("define ") && line.contains(&format!("{symbol}(")))
        .unwrap_or_else(|| panic!("no {symbol} in\n{ir}"));
    let start = ir.find(head).unwrap();
    &ir[start..start + ir[start..].find("\n}").unwrap()]
}

const THROWING: &str = "
class Base { n: number; constructor(n: number) { if (n < 0) throw new Error('neg'); this.n = n; } }
class Derived extends Base { m: number = 2; constructor(n: number) { super(n); } }
export function make(n: number): number { return new Derived(n).m; }
";

const SILENT: &str = "
class Base { n: number; constructor(n: number) { this.n = n; } }
class Derived extends Base { constructor(n: number) { super(n); } }
export function make(n: number): number { return new Derived(n).n; }
";

#[test]
fn a_parent_that_may_throw_keeps_its_frame() {
    let ir = ir(THROWING);
    let derived = body(&ir, "__Derived_constructor");
    assert!(derived.contains("__Base_constructor("), "{derived}");
    assert!(!derived.contains("js_error_new"), "{derived}");
}

#[test]
fn a_frame_silent_parent_stays_inline() {
    let ir = ir(SILENT);
    let derived = body(&ir, "__Derived_constructor");
    assert!(!derived.contains("__Base_constructor("), "{derived}");
}
