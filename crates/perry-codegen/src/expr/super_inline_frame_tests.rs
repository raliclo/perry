//! A parent constructor body `super(...)` inlines names its frame on every
//! call in it (#17255, R-INLINE-FRAMES).
use crate::{compile_module, CompileOptions};

const SOURCE: &str = "
class Base { n: number; constructor(n: number) { if (n < 0) throw new Error('neg'); this.n = n; } }
class Derived extends Base { constructor(n: number) { super(n); } }
export function make(n: number): number { return new Derived(n).n; }
";

#[test]
fn calls_in_an_inlined_parent_body_name_the_parent_frame() {
    let ast = perry_parser::parse_typescript(SOURCE, "sif.ts").unwrap();
    let module = perry_hir::lower_module(&ast, "sif", "sif.ts").unwrap();
    let ir = crate::proto_constants::with_test_census(perry_hir::ProtoCensus::default(), || {
        let options = CompileOptions {
            emit_ir_only: true,
            ..Default::default()
        };
        String::from_utf8(compile_module(&module, options).unwrap()).unwrap()
    });
    let marker = format!("\"{}\"=\"", crate::inst::INLINE_FRAME_ATTR);
    let named = ir
        .match_indices(&marker)
        .map(|(at, _)| &ir[at + marker.len()..])
        .filter_map(|rest| rest.split('"').next())
        .collect::<Vec<_>>();
    assert!(
        named.iter().any(|n| n.ends_with("__Base_constructor")),
        "{named:?}\n{ir}"
    );
    assert!(
        named.iter().all(|n| !n.contains("Derived")),
        "{named:?}"
    );
}
