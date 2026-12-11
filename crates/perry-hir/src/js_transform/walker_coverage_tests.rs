//! The native-instance rewriters reach method calls and closures under every
//! `Expr` variant, not only the ones they enumerate (#10654). `typeof …`
//! lowers to `Expr::TypeOf` and `Math.sin(…)` to `Expr::MathSin`; neither is
//! named by the walkers below.

use std::collections::HashMap;

use crate::ir::{Module, Stmt};
use crate::lower::expr_function::closure_type_params_tests::lower_src;

fn native_calls_named(module: &Module, method: &str) -> usize {
    format!("{module:?}")
        .matches(&format!("method: {method:?}"))
        .count()
}

fn pool() -> (String, String) {
    ("mysql2/promise".to_string(), "Pool".to_string())
}

#[test]
fn a_local_native_call_under_an_unlisted_variant_is_rewritten() {
    let mut module = lower_src(
        r#"import * as net from "net";
        function f() { s.write("x"); return typeof s.write("x"); }
        const s = net.createConnection(80);"#,
    );
    super::fix_local_native_instances(&mut module);
    assert_eq!(
        native_calls_named(&module, "write"),
        2,
        "{:#?}",
        module.functions
    );
}

#[test]
fn an_imported_native_call_under_an_unlisted_variant_is_rewritten() {
    let mut module = lower_src(
        r#"import { pool } from "./db";
        pool.end();
        typeof pool.end();"#,
    );
    let instances = HashMap::from([("pool".to_string(), pool())]);
    for stmt in &mut module.init {
        super::cross_module_natives::fix_native_instance_stmt(stmt, &instances, &HashMap::new());
    }
    assert_eq!(native_calls_named(&module, "end"), 2, "{:#?}", module.init);
}

#[test]
fn a_class_field_native_call_under_an_unlisted_variant_is_rewritten() {
    let mut module = lower_src(
        r#"import * as net from "net";
        class Link {
            s = net.createConnection(80);
            send() { this.s.write("x"); return typeof this.s.write("x"); }
        }"#,
    );
    super::fix_local_native_instances(&mut module);
    assert_eq!(
        native_calls_named(&module, "write"),
        2,
        "{:#?}",
        module.classes
    );
}
