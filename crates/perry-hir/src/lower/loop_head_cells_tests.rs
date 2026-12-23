#![cfg(test)]

use super::*;
use crate::ir::{Expr, Module, Stmt};

fn lower(source: &str) -> Module {
    let parsed = perry_parser::parse_typescript(source, "t.ts").expect("source should parse");
    lower_module(&parsed, "t", "t.ts").expect("source should lower")
}

/// How many head bindings the update of the first loop of `source` gives a new
/// cell, and whether the module body and a function body agree on it.
fn cells(source: &str) -> usize {
    fn count(stmts: &[Stmt]) -> usize {
        let update = stmts
            .iter()
            .find_map(|s| match s {
                Stmt::For { update, .. } => Some(update.as_ref()),
                _ => None,
            })
            .expect("a loop");
        let copies = |e: &Expr| {
            matches!(e, Expr::LocalSet(id, value)
            if matches!(value.as_ref(), Expr::Array(items, None)
                if matches!(&items[..], [Expr::IndexGet { object, .. }]
                    if matches!(object.as_ref(), Expr::LocalGet(from) if from == id))))
        };
        match update {
            Some(Expr::Sequence(steps)) => steps.iter().filter(|e| copies(e)).count(),
            Some(e) => usize::from(copies(e)),
            None => 0,
        }
    }
    let module = count(&lower(source).init);
    let hir = lower(&format!("function run() {{ {source} }}"));
    let run = hir.functions.iter().find(|f| f.name == "run").unwrap();
    assert_eq!(count(&run.body), module, "{source}");
    module
}

#[test]
fn a_binding_shared_with_a_closure_is_copied_before_the_update() {
    for (source, expected) in [
        ("for (let i = 0; i < 4; [i] = [i + 1]) {}", 1),
        ("for (let i = 0; i < 4; ({ i } = { i: i + 1 })) {}", 1),
        ("for (let i = 0; i < 4; ) { (() => { i++; })(); }", 1),
        ("for (let i = 0; (() => i++ < 4)(); ) {}", 1),
        ("for (let i = 0; i < 4; i++) { [0].map(() => i); i++; }", 1),
        ("for (let i = 0; i < 4; [1].map(() => i), i++) {}", 1),
        (
            "for (let i = 0, j = 4; i < j; [i, j] = [i + 1, j - 1]) {}",
            2,
        ),
        ("for (let i = 0, j = 4; i < j; [i] = [i + 1]) {}", 1),
        (
            "for (let [i, j] = [0, 4]; i < j; [i, j] = [i + 1, j - 1]) {}",
            2,
        ),
    ] {
        assert_eq!(cells(source), expected, "{source}");
    }
}

#[test]
fn a_binding_no_write_follows_a_capture_of_stays_a_plain_local() {
    for source in [
        "for (let i = 0; i < 4; i++) {}",
        "for (let i = 0; i < 4; i++) { [0].map(() => i); }",
        "for (let i = 0, j = 9; i < 4; i++, j--) { [0].map(() => i + j); }",
        "for (let i = 0; i < 4; i++) { if (i === 2) i++; }",
        "for (var i = 0; i < 4; [i] = [i + 1]) {}",
        "let i; for (i = 0; i < 4; [i] = [i + 1]) {}",
        "for (let i = 0; i < 4; i++) { for (let j = 0; j < 4; [j] = [j + 1]) {} }",
    ] {
        assert_eq!(cells(source), 0, "{source}");
    }
}

#[test]
fn a_closure_of_the_head_keeps_the_binding_of_the_head() {
    let hir = lower("for (let i = 0, get = () => i; i < 4; [i] = [i + 1]) get();");
    assert!(hir
        .init
        .iter()
        .any(|s| matches!(s, Stmt::For { init: Some(init), .. }
        if matches!(init.as_ref(), Stmt::Expr(Expr::LocalSet(_, value))
            if matches!(value.as_ref(), Expr::Array(..))))));
}

/// `q.push(x)` names `q` in the node itself; on a cell it is a method call on
/// the list, and no node pushes onto the cell.
#[test]
fn a_list_in_a_cell_is_reached_by_method_calls() {
    let hir = lower(
        "for (let q = [3]; q.length; (() => { q = q.slice(1); })()) { q.push(1); q.push(...[2]); q.unshift(0); q.splice(0, 1, 5); q.pop(); q.shift(); q.copyWithin(0, 1); }",
    );
    let text = format!("{:?}", hir.init);
    for node in [
        "ArrayPush",
        "ArrayUnshift",
        "ArraySplice",
        "ArrayPop",
        "ArrayShift",
        "ArrayCopyWithin {",
    ] {
        assert!(!text.contains(node), "{node}: {text}");
    }
}
