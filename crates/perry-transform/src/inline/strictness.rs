//! Whether the strictness of its function decides what a body does.
//!
//! A refused store or `delete` throws in strict code and is silent in sloppy
//! code. These nodes carry no flag of their own: codegen asks the function
//! that holds them. A copied body is held by the caller, so it is copied only
//! where the caller's strictness is its own, or where nothing in it asks.

use perry_hir::walker::{any_expr_child, stmt_any_expr};
use perry_hir::{Expr, Function, Stmt};

/// Whether `func` means the same in a caller whose code is `strict`.
pub(crate) fn keeps_meaning(func: &Function, strict: bool) -> bool {
    func.is_strict == strict || !asks_strictness(&func.body)
}

/// Whether codegen asks the enclosing function's strictness for `stmts`.
fn asks_strictness(stmts: &[Stmt]) -> bool {
    stmts
        .iter()
        .any(|stmt| stmt_any_expr(stmt, &mut expr_asks_strictness))
}

/// [`asks_strictness`] of one expression. A nested closure answers for itself.
pub(crate) fn expr_asks_strictness(expr: &Expr) -> bool {
    match expr {
        Expr::IndexSet { .. }
        | Expr::PropertySet { .. }
        | Expr::PropertyUpdate { .. }
        | Expr::Uint8ArraySet { .. }
        | Expr::BufferIndexSet { .. }
        | Expr::Delete(_)
        | Expr::ProxyDelete { .. } => true,
        Expr::Closure { .. } => false,
        _ => any_expr_child(expr, expr_asks_strictness),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use perry_hir::types::Type;
    use perry_hir::{Module, Param};
    use std::collections::HashMap;

    const CALLEE: u32 = 1;

    fn function(id: u32, params: &[u32], is_strict: bool, value: Expr) -> Function {
        let param = |id: &u32| Param {
            byte_offset: 0,
            id: *id,
            name: format!("p{id}"),
            ty: Type::Any,
            default: None,
            decorators: Vec::new(),
            is_rest: false,
            optional: false,
            arguments_object: None,
        };
        Function {
            byte_offset: 0,
            id,
            name: format!("f{id}"),
            type_params: Vec::new(),
            params: params.iter().map(param).collect(),
            return_type: Type::Any,
            body: vec![Stmt::Return(Some(value), 0)],
            is_async: false,
            is_generator: false,
            is_exported: false,
            captures: Vec::new(),
            decorators: Vec::new(),
            was_plain_async: false,
            was_unrolled: false,
            construct_only: false,
            is_strict,
        }
    }

    /// Whether `return callee(o)` keeps its call when the caller is `caller`.
    fn keeps_the_call(callee: bool, caller: bool, value: Expr) -> bool {
        let call = Expr::Call {
            byte_end: 0,
            callee: Box::new(Expr::FuncRef(CALLEE)),
            args: vec![Expr::LocalGet(20)],
            type_args: Vec::new(),
            byte_offset: 0,
            callee_text: None,
        };
        let mut module = Module::new("test");
        module.functions = vec![
            function(CALLEE, &[10], callee, value),
            // Async: never a candidate itself, so its calls are inlined.
            Function {
                is_async: true,
                ..function(2, &[20], caller, call)
            },
        ];
        crate::inline::inline_functions(
            &mut module,
            &HashMap::new(),
            &HashMap::new(),
            &HashMap::new(),
        );
        module.functions[1].body.iter().any(|stmt| {
            stmt_any_expr(stmt, &mut |e| {
                matches!(e, Expr::Call { callee, .. } if matches!(**callee, Expr::FuncRef(CALLEE)))
            })
        })
    }

    #[test]
    fn a_store_is_copied_only_between_functions_of_one_strictness() {
        let object = || Box::new(Expr::LocalGet(10));
        let key = || Box::new(Expr::String("a".into()));
        let one = || Box::new(Expr::Integer(1));
        let named = || Expr::property_set_unsited(object(), "a".into(), one());
        let keyed = || Expr::index_set_at(object(), key(), one(), 0);
        let read = || Expr::index_get_at(object(), key(), 0);
        for (callee, caller) in [(true, false), (false, true)] {
            assert!(keeps_the_call(callee, caller, named()));
            assert!(keeps_the_call(callee, caller, keyed()));
            assert!(keeps_the_call(
                callee,
                caller,
                Expr::Delete(Box::new(read()))
            ));
            assert!(!keeps_the_call(callee, caller, read()));
        }
        for strict in [true, false] {
            assert!(!keeps_the_call(strict, strict, named()));
            assert!(!keeps_the_call(strict, strict, keyed()));
        }
    }
}
