use perry_hir::{lower_module, Expr, Stmt};
use perry_parser::parse_typescript;

fn expr_calls_const_assign_throw(expr: &Expr) -> bool {
    match expr {
        Expr::Call { callee, args, .. } => {
            matches!(
                callee.as_ref(),
                Expr::ExternFuncRef { name, .. } if name == "js_throw_type_error_const_assignment"
            ) || expr_calls_const_assign_throw(callee)
                || args.iter().any(expr_calls_const_assign_throw)
        }
        Expr::Sequence(exprs) | Expr::Array(exprs, _) => {
            exprs.iter().any(expr_calls_const_assign_throw)
        }
        Expr::LocalSet(_, inner)
        | Expr::Unary { operand: inner, .. }
        | Expr::Await(inner, _)
        | Expr::TypeOf(inner)
        | Expr::ObjectCoerce(inner) => expr_calls_const_assign_throw(inner),
        Expr::Binary { left, right, .. }
        | Expr::Compare { left, right, .. }
        | Expr::Logical { left, right, .. } => {
            expr_calls_const_assign_throw(left) || expr_calls_const_assign_throw(right)
        }
        Expr::Conditional {
            condition,
            then_expr,
            else_expr,
            ..
        } => {
            expr_calls_const_assign_throw(condition)
                || expr_calls_const_assign_throw(then_expr)
                || expr_calls_const_assign_throw(else_expr)
        }
        _ => false,
    }
}

fn stmts_call_const_assign_throw(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|stmt| match stmt {
        Stmt::Expr(e) | Stmt::Throw(e) => expr_calls_const_assign_throw(e),
        Stmt::Let { init: Some(e), .. } | Stmt::Return(Some(e), _) => {
            expr_calls_const_assign_throw(e)
        }
        Stmt::If {
            condition,
            then_branch,
            else_branch,
        } => {
            expr_calls_const_assign_throw(condition)
                || stmts_call_const_assign_throw(then_branch)
                || else_branch
                    .as_deref()
                    .is_some_and(stmts_call_const_assign_throw)
        }
        Stmt::While { condition, body } | Stmt::DoWhile { condition, body } => {
            expr_calls_const_assign_throw(condition) || stmts_call_const_assign_throw(body)
        }
        Stmt::For {
            init,
            condition,
            update,
            body,
        } => {
            init.as_deref()
                .is_some_and(|s| stmts_call_const_assign_throw(std::slice::from_ref(s)))
                || condition
                    .as_ref()
                    .is_some_and(expr_calls_const_assign_throw)
                || update.as_ref().is_some_and(expr_calls_const_assign_throw)
                || stmts_call_const_assign_throw(body)
        }
        Stmt::Try {
            body,
            catch,
            finally,
            ..
        } => {
            stmts_call_const_assign_throw(body)
                || catch
                    .as_ref()
                    .is_some_and(|c| stmts_call_const_assign_throw(&c.body))
                || finally
                    .as_deref()
                    .is_some_and(stmts_call_const_assign_throw)
        }
        Stmt::Labeled { body, .. } => stmts_call_const_assign_throw(std::slice::from_ref(body)),
        Stmt::Switch {
            discriminant,
            cases,
            ..
        } => {
            expr_calls_const_assign_throw(discriminant)
                || cases.iter().any(|c| stmts_call_const_assign_throw(&c.body))
        }
        _ => false,
    })
}

fn lower_init(source: &str) -> Vec<Stmt> {
    let parsed = parse_typescript(source, "for-head-const.ts").expect("parse");
    lower_module(&parsed, "test", "for-head-const.ts")
        .expect("lower")
        .init
}

fn lower_fn(source: &str, name: &str) -> Vec<Stmt> {
    let parsed = parse_typescript(source, "for-head-const.ts").expect("parse");
    lower_module(&parsed, "test", "for-head-const.ts")
        .expect("lower")
        .functions
        .into_iter()
        .find(|f| f.name == name)
        .expect("function")
        .body
}

#[test]
fn const_binding_in_for_head_emits_const_assignment_throw() {
    let module_cases = [
        ("for-of module", "const x = 0; for (x of [1]) {}"),
        ("paren for-of module", "const x = 0; for ((x) of [1]) {}"),
        ("for-in module", "const y = 'k'; for (y in { a: 1 }) {}"),
        (
            "for-await gen module",
            "async function* g() { yield 1; } const z = 0; for await (z of g()) {}",
        ),
        (
            "for-await custom module",
            "const it: any = {}; const z = 0; for await (z of it) {}",
        ),
    ];
    for (label, src) in module_cases {
        let stmts = lower_init(src);
        assert!(
            stmts_call_const_assign_throw(&stmts),
            "{label} must emit js_throw_type_error_const_assignment: {stmts:?}"
        );
    }

    let fn_cases = [
        (
            "for-of function",
            "function f() { const x = 0; for (x of [1]) {} }",
        ),
        (
            "paren for-of function",
            "function f() { const x = 0; for ((x) of [1]) {} }",
        ),
        (
            "for-in function",
            "function f() { const y = 'k'; for (y in { a: 1 }) {} }",
        ),
        (
            "for-await gen function",
            "async function* g() { yield 1; } async function f() { const z = 0; for await (z of g()) {} }",
        ),
        (
            "for-await custom function",
            "async function f(it: any) { const z = 0; for await (z of it) {} }",
        ),
    ];
    for (label, src) in fn_cases {
        let stmts = lower_fn(src, "f");
        assert!(
            stmts_call_const_assign_throw(&stmts),
            "{label} must emit js_throw_type_error_const_assignment: {stmts:?}"
        );
    }
}

#[test]
fn fresh_decl_and_mutable_for_head_do_not_throw() {
    let module_cases = [
        ("for-of const decl", "for (const x of [1]) {}"),
        ("for-of let decl", "for (let x of [1]) {}"),
        ("for-of let assign", "let x = 0; for (x of [1]) {}"),
        ("for-in const decl", "for (const y in { a: 1 }) {}"),
        ("for-in let assign", "let y = ''; for (y in { a: 1 }) {}"),
        (
            "for-await const decl",
            "async function* g() { yield 1; } for await (const z of g()) {}",
        ),
        (
            "for-await let assign",
            "async function* g() { yield 1; } let z = 0; for await (z of g()) {}",
        ),
    ];
    for (label, src) in module_cases {
        let stmts = lower_init(src);
        assert!(
            !stmts_call_const_assign_throw(&stmts),
            "{label} must not emit js_throw_type_error_const_assignment: {stmts:?}"
        );
    }
}
