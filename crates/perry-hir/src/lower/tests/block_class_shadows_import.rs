//! #17725: a class declared in a scope and a `node:` import of the same name
//! are two bindings.

use crate::ir::{Expr, Module};

fn lower(source: &str) -> Module {
    let module = perry_parser::parse_typescript(source, "t.ts").expect("source parses");
    crate::lower::lower_module(&module, "t", "t.ts").expect("source lowers")
}

/// The class names of the module's `new` expressions, in source order.
fn constructed(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    crate::walker::module_for_each_expr(&lower(source), &mut |e| {
        if let Expr::New { class_name, .. } = e {
            names.push(class_name.clone());
        }
    });
    names
}

#[test]
fn the_class_of_the_block_is_constructed_inside_it() {
    let hir = lower(
        "import { EventEmitter } from 'node:events'; { class EventEmitter { inner = true; } new EventEmitter(); }",
    );
    let own = &hir.classes[0].name;
    assert_ne!(own, "EventEmitter");
    assert_eq!(
        constructed(
            "import { EventEmitter } from 'node:events'; { class EventEmitter { inner = true; } new EventEmitter(); }",
        ),
        [own.clone()]
    );
}

#[test]
fn the_import_is_constructed_after_the_block() {
    let alone = constructed("import { Readable } from 'node:stream'; new Readable();");
    let after = constructed(
        "import { Readable } from 'node:stream'; { class Readable {} } new Readable();",
    );
    assert_eq!(after, alone);
}
