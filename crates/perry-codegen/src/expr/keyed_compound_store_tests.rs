//! `o[k] op= v`, `o[k] ??= v` and `o[k]++` read and store through the same
//! keyed entries as `o[k]` and `o[k] = v`.

fn body_of_run(statement: &str) -> String {
    let source = format!(
        "function run(table: Record<string, number>, names: string[], at: number) {{ {statement} }}\n\
         run({{ a: 1 }}, [\"a\"], 0);"
    );
    let ast = perry_parser::parse_typescript(&source, "keyed_compound.ts").unwrap();
    let hir = perry_hir::lower_module(&ast, "keyed_compound", "keyed_compound.ts").unwrap();
    let options = crate::CompileOptions {
        emit_ir_only: true,
        ..Default::default()
    };
    let ir = String::from_utf8(crate::compile_module(&hir, options).unwrap()).unwrap();
    // Every version the compiler makes of `run`.
    let is_run = |function: &&str| {
        let header = function.lines().next().unwrap();
        header.contains("@perry_fn_keyed_compound__run")
    };
    let bodies: Vec<_> = ir
        .split("\ndefine ")
        .filter(is_run)
        .map(|function| function.split("\n}").next().unwrap())
        .collect();
    assert!(!bodies.is_empty(), "no function run:\n{ir}");
    bodies.join("\n")
}

/// The store is the keyed one with the assignment's own `Throw` flag, and no
/// entry without that flag is left.
fn assert_keyed_store(statement: &str, strict: bool) {
    let body = body_of_run(&if strict {
        format!("\"use strict\"; {statement}")
    } else {
        statement.to_string()
    });
    let stores: Vec<_> = body
        .lines()
        .filter(|line| line.contains("call double @js_put_value_set_dynamic("))
        .collect();
    let flag = if strict { "i32 1)" } else { "i32 0)" };
    assert!(!stores.is_empty(), "{statement}:\n{body}");
    assert!(
        stores.iter().all(|store| store.contains(flag)),
        "{statement}: {stores:?}"
    );
    for entry in [
        "@js_typed_feedback_array_set_string_key(",
        "@js_typed_feedback_object_set_index_polymorphic(",
        "@js_put_value_set(",
    ] {
        assert!(!body.contains(entry), "{statement} calls {entry}:\n{body}");
    }
}

#[test]
fn a_compound_store_is_the_keyed_store_of_an_assignment() {
    for statement in [
        "table[names[at]] = 1;",
        "table[names[at]] += 1;",
        "table[names[at]] ??= 1;",
        "table[names[at]] ||= 1;",
        "table[names[at]] &&= 1;",
        "table[\"k\" + at] += 1;",
        "table[names[at]]++;",
        "--table[names[at]];",
    ] {
        assert_keyed_store(statement, true);
        assert_keyed_store(statement, false);
    }
}

#[test]
fn an_update_reads_through_the_keyed_probe() {
    for statement in ["table[names[at]]++;", "--table[names[at]];"] {
        let body = body_of_run(statement);
        assert!(body.contains("@perry_probe_get_keyed("), "{body}");
    }
}
