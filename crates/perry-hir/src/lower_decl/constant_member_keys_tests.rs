//! Which member keys a constant of the statement list names.

use crate::ir::Class;

fn classes(source: &str) -> Vec<Class> {
    let ast = perry_parser::parse_typescript(source, "keys.ts").expect("parses");
    crate::lower_module(&ast, "keys", "keys.ts")
        .expect("lowers")
        .classes
}

fn evaluated(source: &str) -> bool {
    let classes = classes(source);
    let class = classes.iter().find(|c| c.name == "C").expect("class C");
    class.has_evaluated_members() || class.fields.iter().any(|f| f.key_expr.is_some())
}

#[test]
fn a_constant_of_the_list_names_the_member() {
    for source in [
        "const K = 'k'; class C { get [K]() { return 1 } } new C();",
        "export const K = 'k'; export class C { [K]() { return 1 } }",
        "const K = 'k' as const; export default class C { get [K]() { return 1 } }",
        "const K = 'k'; class C { [K] = 1; b = 2 } new C();",
        "function f() { const K = 'k'; class C { get [K]() { return 1 } } return new C() } f();",
    ] {
        assert!(!evaluated(source), "{source}");
    }
}

#[test]
fn the_getter_is_the_named_one() {
    let classes = classes("const K = 'k'; class C { get [K]() { return 1 } } new C();");
    let class = classes.iter().find(|c| c.name == "C").expect("class C");
    assert!(class.getters.iter().any(|(name, _)| name == "k"));
    assert!(!class.has_evaluated_accessor());
}

#[test]
fn a_constant_field_is_a_named_field() {
    let classes = classes("const K = 'k'; class C { a = 0; [K] = 1; b = 2 } new C();");
    let class = classes.iter().find(|c| c.name == "C").expect("class C");
    let names: Vec<&str> = class.fields.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["a", "k", "b"]);
    assert!(class.fields.iter().all(|f| f.key_expr.is_none()));
}

#[test]
fn any_other_key_stays_evaluated() {
    for source in [
        // Not a constant.
        "let K = 'k'; class C { get [K]() { return 1 } } new C();",
        "const K = String('k'); class C { get [K]() { return 1 } } new C();",
        // Read in its dead zone.
        "class C { get [K]() { return 1 } } const K = 'k'; new C();",
        "function f() { class C { get [K]() { return 1 } } return new C() } const K = 'k'; f();",
        // Another scope: the key may be read before the constant has a value.
        "const K = 'k'; { let K = 'j'; class C { get [K]() { return 1 } } new C() }",
        "const K = 'k'; function f(K: string) { class C { get [K]() { return 1 } } return new C() } f('j');",
        // Names that brackets change.
        "const K = 'constructor'; class C { [K]() { return 1 } } new C();",
    ] {
        assert!(evaluated(source), "{source}");
    }
}
