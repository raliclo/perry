//! `BindingFacts::entry_undef`: a defaulted parameter a call may give no
//! value holds `undefined` from the entry until its default is assigned,
//! while the binding's other facts state the value after it.

use super::*;

/// The facts of parameter 0 of function `f` in the program `src`.
fn param0(src: &str) -> crate::bindings::BindingFacts {
    let module = perry_parser::parse_typescript(src, "t.ts").expect("parses");
    let hir = perry_hir::lower_module(&module, "t", "t.ts").expect("lowers");
    let mut cfg = FactsConfig::default();
    cfg.max_work.get_or_insert(50_000_000);
    let pf = crate::compute(&[("t.ts".to_string(), &hir)], &cfg);
    let id = hir
        .functions
        .iter()
        .find(|g| g.name == "f")
        .expect("f")
        .params[0]
        .id;
    pf.bindings_for("t.ts")
        .expect("module bindings")
        .locals
        .iter()
        .find(|(l, _)| *l == id)
        .expect("the parameter's binding")
        .1
        .clone()
}

const F: &str = "function f(d: any = 21) { return () => d; }\n";

#[test]
fn a_call_that_may_give_no_value() {
    for call in [
        "f()();",
        "f(undefined)();",
        "f(5)(); f()();",
        "const xs: any[] = []; f(xs[0])();",
        "const g: any = f; g()();",
        "f(...[])();",
        "f(process.argv.length > 9 ? 1 : undefined)();",
        "(globalThis as any).f = f;",
    ] {
        let b = param0(&format!("{F}{call}"));
        assert!(b.entry_undef, "{call}");
    }
    let b = param0(&format!("{F}f()(); f(5)();"));
    assert_eq!(b.prims, crate::model::prim::NUM, "after the default");
    assert_eq!(b.int_range, Some((5, 21)));
}

#[test]
fn every_call_gives_a_value() {
    assert!(!param0(&format!("{F}f(5)(); f(6)();")).entry_undef);
}

/// A parameter without a default keeps the `undefined` in its own node.
#[test]
fn a_parameter_without_a_default() {
    let b = param0("function f(d?: any) { return () => d; }\nf()(); f(5)();");
    assert!(!b.entry_undef);
    assert_eq!(b.prims, crate::model::prim::NUM | crate::model::prim::UNDEF);
}
