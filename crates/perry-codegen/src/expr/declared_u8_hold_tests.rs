//! R-TA-HOLD, unproven stores (`expr::ta_hold`): a store into a binding only
//! declared `Uint8Array` tries the held length and base first and keeps its
//! complete guarded store, and `charCodeAt` of a declared string is no reason
//! to refuse the loop.
use crate::expr::class_field_barrier_tests::ir_opts;

fn function(source: &str, name: &str) -> String {
    let ast = perry_parser::parse_typescript(source, "main.ts").unwrap();
    let m = perry_hir::lower_module(&ast, "main.ts", "main.ts").unwrap();
    let ir = String::from_utf8(crate::compile_module(&m, ir_opts()).unwrap())
        .expect("LLVM IR should be UTF-8");
    ir.split("\ndefine ")
        .find(|f| f.lines().next().is_some_and(|l| l.contains(name)))
        .and_then(|f| f.split("\n}").next())
        .unwrap_or_else(|| panic!("no function `{name}`:\n{ir}"))
        .to_string()
}

fn put(text: &str) -> String {
    function(
        &format!(
            "function put(b: Uint8Array, s: {text}, n: number): void {{
               for (let i = 0; i < n; i++) b[i] = s.charCodeAt(i);
             }}
             const list: any[] = [new Uint8Array(new ArrayBuffer(8), 2, 4), [1]];
             for (const b of list) put(b, 'ab' as any, 2);"
        ),
        "__put",
    )
}

#[test]
fn a_declared_store_in_a_char_loop_tries_the_held_pair_first() {
    let f = put("string");
    assert_eq!(f.matches("; ta.hold.entry").count(), 1, "{f}");
    let held = f
        .split("\nu8h.set.store")
        .nth(1)
        .unwrap_or_else(|| panic!("no held store:\n{f}"));
    let held = &held[..held.find("br label").expect("the block's end")];
    assert!(held.contains("store atomic i8 "), "{held}");
    assert!(!held.contains("call "), "{held}");
    // Any other receiver, index or value takes the store it took before.
    assert!(
        f.contains("\nu8d.set.store") || f.contains("\nu8c.set.store"),
        "{f}"
    );
    assert!(
        f.contains("\nu8d.set.slow") || f.contains("\nu8c.set.slow"),
        "{f}"
    );
}

#[test]
fn a_char_read_of_an_undeclared_receiver_is_a_call() {
    let f = put("any");
    assert!(!f.contains("; ta.hold.entry"), "{f}");
    assert!(!f.contains("\nu8h.set.store"), "{f}");
}
