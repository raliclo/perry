//! The call of a SuperProperty: `super.m(..)`, `super[key](..)` and the same
//! as the tag of a template (ECMA-262 13.3.7.1, 13.3.11.1). The lookup starts
//! above the home object, and the receiver is the current `this`.

use anyhow::Result;
use swc_ecma_ast as ast;

use crate::ir::*;
use crate::lower::{expr_misc, lower_expr, LoweringContext};

/// The call of `super_prop` with the lowered `args`, which it takes;
/// `spread_args` is the same list where one of them is a spread. `None`
/// outside a class body and an object literal's method, with `args` left.
pub(in crate::lower) fn super_member_call(
    ctx: &mut LoweringContext,
    super_prop: &ast::SuperPropExpr,
    byte_offset: u32,
    args: &mut Vec<Expr>,
    spread_args: Option<&[CallArg]>,
) -> Result<Option<Expr>> {
    let home_id = ctx.object_super_home_stack.last().copied();
    if let (Some(home_id), Some(spread_args)) = (home_id, spread_args) {
        let key = match &super_prop.prop {
            ast::SuperProp::Ident(i) => Expr::String(i.sym.to_string()),
            ast::SuperProp::Computed(c) => lower_expr(ctx, &c.expr)?,
        };
        return Ok(Some(Expr::CallSpread {
            byte_offset: 0,
            byte_end: 0,
            callee: Box::new(Expr::ObjectSuperPropertyGet {
                home: Box::new(Expr::LocalGet(home_id)),
                key: Box::new(key),
                receiver: Box::new(Expr::This),
            }),
            args: spread_args.to_vec(),
            type_args: Vec::new(),
            callee_text: None,
        }));
    }

    let (home, key) = match &super_prop.prop {
        ast::SuperProp::Ident(ident) => {
            let method = ident.sym.to_string();
            match home_id {
                Some(id) => (Expr::LocalGet(id), Expr::String(method)),
                None => return Ok(Some(named_call(method, args, spread_args))),
            }
        }
        ast::SuperProp::Computed(computed) => {
            let home = match home_id {
                Some(id) => Expr::LocalGet(id),
                None => {
                    // `super['getThis']()` in a CLASS method with a string-
                    // literal key is a super METHOD CALL — route it through
                    // SuperMethodCall (the ident-form path) so it binds the
                    // current `this` as receiver. Without this it fell through
                    // to a generic property-get-then-call that lost the
                    // receiver binding (test262 super/prop-expr-cls-ref-this).
                    if let Some(method) = literal_key(&computed.expr) {
                        return Ok(Some(named_call(method, args, spread_args)));
                    }
                    // A dynamic computed key still denotes a SuperProperty
                    // reference. Its lookup starts at the current class's
                    // home object's prototype, while the call receiver is
                    // the current `this`. Rewriting it to `this[key]`
                    // re-selects an override on the derived class (and for
                    // `super[Symbol.iterator]()` recurses forever).
                    match expr_misc::class_super_home(ctx) {
                        Some(home) => home,
                        None => return Ok(None),
                    }
                }
            };
            (home, lower_expr(ctx, &computed.expr)?)
        }
    };
    Ok(Some(Expr::ObjectSuperMethodCall {
        byte_offset,
        home: Box::new(home),
        key: Box::new(key),
        receiver: Box::new(Expr::This),
        args: std::mem::take(args),
    }))
}

fn named_call(method: String, args: &mut Vec<Expr>, spread_args: Option<&[CallArg]>) -> Expr {
    match spread_args {
        Some(spread_args) => Expr::SuperMethodCallSpread {
            method,
            args: spread_args.to_vec(),
        },
        None => Expr::SuperMethodCall {
            method,
            args: std::mem::take(args),
        },
    }
}

fn literal_key(key: &ast::Expr) -> Option<String> {
    match key {
        ast::Expr::Lit(ast::Lit::Str(s)) => s.value.as_str().map(|s| s.to_string()),
        ast::Expr::Lit(ast::Lit::Num(n))
            if n.value.is_finite()
                && n.value.fract() == 0.0
                && n.value >= i64::MIN as f64
                && n.value <= i64::MAX as f64 =>
        {
            Some(if n.value == 0.0 {
                "0".to_string()
            } else {
                (n.value as i64).to_string()
            })
        }
        _ => None,
    }
}
