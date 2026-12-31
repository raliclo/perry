//! Expression evaluator for #6559.
//!
//! Supported expression subset: identifiers (scope chain → real globals),
//! `this`, literals (string/number/bool/null/regex), template literals,
//! array/object literals (incl. spread), function/arrow expressions
//! (closures over interpreter scopes), unary/update/binary/logical/ternary/
//! sequence operators, `typeof`/`instanceof`/`in`/`delete`, assignments
//! (plain, compound, logical, destructuring), member + computed access,
//! optional chaining, calls (host functions, host methods, interpreted
//! closures — with `this` bound like the runtime binds it), `new` on
//! host constructors / builtin error types / RegExp, and classes with
//! `super`, `new.target` and private members (`class.rs`).
//!
//! Everything else throws the #6559 diagnostic naming the construct.

use perry_parser::swc_ecma_ast as ast;

use super::bridge::{self, throw_unsupported};
use super::class::{self, private_get, private_set, super_get, super_reference, super_set};
use super::interp::{self, Ctx, FnKind};
use super::{env, root_get, root_push, roots_truncate};

pub(crate) fn eval_expr(ctx: &Ctx, expr: &ast::Expr, env_idx: usize) -> f64 {
    // #7803: the interpreter's cooperative GC safepoint. Inert unless
    // `PERRY_GC_INTERP_SAFEPOINTS=1` — see `super::interp_safepoint`.
    super::interp_safepoint();
    use ast::Expr::*;
    match expr {
        Paren(p) => eval_expr(ctx, &p.expr, env_idx),
        Ident(i) => eval_ident(ctx, &i.sym, env_idx),
        This(_) => class::this_value(ctx, env_idx),
        Lit(l) => eval_lit(l),
        Tpl(t) => eval_template(ctx, t, env_idx),
        Array(a) => eval_array_lit(ctx, a, env_idx),
        Object(o) => eval_object_lit(ctx, o, env_idx),
        Fn(f) => match &f.ident {
            Some(name) => interp::make_named_function(ctx, &f.function, &name.sym, env_idx),
            None => interp::make_function(ctx, &f.function, FnKind::Ordinary, env_idx),
        },
        Arrow(a) => interp::make_arrow(ctx, a, env_idx),
        Unary(u) => eval_unary(ctx, u, env_idx),
        Update(u) => eval_update(ctx, u, env_idx),
        Bin(b) => eval_binary(ctx, b, env_idx),
        Assign(a) => eval_assign(ctx, a, env_idx),
        Cond(c) => {
            let test = eval_expr(ctx, &c.test, env_idx);
            if bridge::truthy(test) {
                eval_expr(ctx, &c.cons, env_idx)
            } else {
                eval_expr(ctx, &c.alt, env_idx)
            }
        }
        Member(m) => eval_member(ctx, m, env_idx),
        Call(c) => eval_call(ctx, c, env_idx),
        New(n) => eval_new(ctx, n, env_idx),
        Seq(s) => {
            let mut last = bridge::undefined();
            for e in &s.exprs {
                last = eval_expr(ctx, e, env_idx);
            }
            last
        }
        OptChain(o) => eval_opt_chain(ctx, o, env_idx),
        // `steps` takes these out of every function that can have them.
        Await(_) => throw_unsupported("await outside an async function"),
        Yield(_) => throw_unsupported("yield outside a generator"),
        Class(c) => {
            let name = c.ident.as_ref().map(|name| &*name.sym);
            class::eval_class(ctx, &c.class, name, "", env_idx)
        }
        TaggedTpl(t) => eval_tagged_template(ctx, t, env_idx),
        SuperProp(prop) => {
            let (this_idx, base_idx, key_idx) = super_reference(ctx, prop, env_idx);
            let value = super_get(this_idx, base_idx, key_idx);
            roots_truncate(this_idx);
            value
        }
        MetaProp(m) if m.kind == ast::MetaPropKind::NewTarget => class::new_target(env_idx),
        MetaProp(_) => throw_unsupported("import.meta"),
        PrivateName(_) => throw_unsupported("private name (#field)"),
        Invalid(_) => throw_unsupported("invalid expression"),
        _ => throw_unsupported("expression form outside the interpreter subset"),
    }
}

/// Evaluate the value of a binding or property `name`, which an anonymous
/// function or class takes as its own.
pub(super) fn eval_named(ctx: &Ctx, expr: &ast::Expr, env_idx: usize, name: &str) -> f64 {
    let is_function = match expr {
        ast::Expr::Paren(p) => return eval_named(ctx, &p.expr, env_idx, name),
        ast::Expr::Class(c) if c.ident.is_none() => {
            return class::eval_class(ctx, &c.class, None, name, env_idx);
        }
        ast::Expr::Fn(f) => f.ident.is_none(),
        ast::Expr::Arrow(_) => true,
        _ => false,
    };
    let value = eval_expr(ctx, expr, env_idx);
    if !is_function {
        return value;
    }
    let value_idx = root_push(value);
    interp::set_function_name(root_get(value_idx), name);
    let value = root_get(value_idx);
    roots_truncate(value_idx);
    value
}

// ── identifiers ────────────────────────────────────────────────────────────

fn eval_ident(ctx: &Ctx, name: &str, env_idx: usize) -> f64 {
    let _ = ctx;
    if let Some(v) = env::lookup(root_get(env_idx), name) {
        return v;
    }
    match name {
        "undefined" => return bridge::undefined(),
        "NaN" => return bridge::make_number(f64::NAN),
        "Infinity" => return bridge::make_number(f64::INFINITY),
        "globalThis" => return root_get(ctx.global_idx),
        _ => {}
    }
    let global =
        bridge::global_lookup(root_get(ctx.global_idx), root_get(ctx.intrinsics_idx), name);
    if !bridge::is_undefined(global) {
        return global;
    }
    if global_has_own(ctx, name) {
        return global;
    }
    bridge::throw_reference_error(&format!("{name} is not defined"))
}

fn global_has_own(ctx: &Ctx, name: &str) -> bool {
    let global = root_get(ctx.global_idx);
    bridge::global_has_property(global, name)
        || !bridge::is_undefined(bridge::global_lookup(
            global,
            root_get(ctx.intrinsics_idx),
            name,
        ))
}

// ── literals ───────────────────────────────────────────────────────────────

fn eval_lit(lit: &ast::Lit) -> f64 {
    match lit {
        ast::Lit::Str(s) => bridge::make_string(&String::from_utf8_lossy(s.value.as_bytes())),
        ast::Lit::Num(n) => bridge::make_number(n.value),
        ast::Lit::Bool(b) => bridge::boolean(b.value),
        ast::Lit::Null(_) => bridge::null(),
        ast::Lit::Regex(r) => bridge::make_regex(&r.exp, &r.flags),
        ast::Lit::BigInt(n) => bridge::make_bigint(&n.value.to_string()),
        ast::Lit::JSXText(_) => throw_unsupported("JSX"),
    }
}

fn eval_template(ctx: &Ctx, tpl: &ast::Tpl, env_idx: usize) -> f64 {
    // quasi0 expr0 quasi1 expr1 … quasiN — build via the runtime's dynamic
    // string concat so ToString semantics match compiled code exactly.
    let acc_idx = root_push(bridge::make_string(cooked_str(&tpl.quasis[0]).as_ref()));
    for (i, e) in tpl.exprs.iter().enumerate() {
        let v = eval_expr(ctx, e, env_idx);
        let v_idx = root_push(v);
        let s = bridge::to_string_value(root_get(v_idx));
        let joined = unsafe { crate::value::js_dynamic_string_or_number_add(root_get(acc_idx), s) };
        super::root_set(acc_idx, joined);
        roots_truncate(v_idx);
        let quasi = bridge::make_string(cooked_str(&tpl.quasis[i + 1]).as_ref());
        let joined =
            unsafe { crate::value::js_dynamic_string_or_number_add(root_get(acc_idx), quasi) };
        super::root_set(acc_idx, joined);
    }
    let result = root_get(acc_idx);
    roots_truncate(acc_idx);
    result
}

fn cooked_str(q: &ast::TplElement) -> String {
    match &q.cooked {
        Some(c) => String::from_utf8_lossy(c.as_bytes()).into_owned(),
        None => q.raw.to_string(),
    }
}

fn eval_array_lit(ctx: &Ctx, a: &ast::ArrayLit, env_idx: usize) -> f64 {
    let arr_idx = root_push(bridge::array_new());
    for elem in &a.elems {
        match elem {
            None => bridge::array_push_rooted(arr_idx, f64::from_bits(crate::value::TAG_HOLE)),
            Some(e) if e.spread.is_some() => {
                let src = eval_expr(ctx, &e.expr, env_idx);
                super::iterate::for_each(src, |value| {
                    bridge::array_push_rooted(arr_idx, value);
                    None::<()>
                });
            }
            Some(e) => {
                let v = eval_expr(ctx, &e.expr, env_idx);
                bridge::array_push_rooted(arr_idx, v);
            }
        }
    }
    let arr = bridge::attach_intrinsic_prototype(
        root_get(arr_idx),
        root_get(ctx.intrinsics_idx),
        "Array",
    );
    roots_truncate(arr_idx);
    arr
}

fn eval_object_lit(ctx: &Ctx, o: &ast::ObjectLit, env_idx: usize) -> f64 {
    let object = bridge::attach_intrinsic_prototype(
        bridge::object_new(),
        root_get(ctx.intrinsics_idx),
        "Object",
    );
    let obj_idx = root_push(object);
    for prop in &o.props {
        match prop {
            ast::PropOrSpread::Spread(s) => {
                let src = eval_expr(ctx, &s.expr, env_idx);
                if !bridge::is_nullish(src) {
                    // SAFETY: live values.
                    unsafe { crate::object::js_object_assign_one(root_get(obj_idx), src) };
                }
            }
            ast::PropOrSpread::Prop(p) => match p.as_ref() {
                ast::Prop::Shorthand(ident) => {
                    let value = eval_ident(ctx, &ident.sym, env_idx);
                    let value_idx = root_push(value);
                    bridge::set_member(root_get(obj_idx), &ident.sym, root_get(value_idx));
                    roots_truncate(value_idx);
                }
                ast::Prop::KeyValue(kv) => {
                    let name = match &kv.key {
                        ast::PropName::Ident(name) => &*name.sym,
                        _ => "",
                    };
                    let value = if name.is_empty() {
                        eval_expr(ctx, &kv.value, env_idx)
                    } else {
                        eval_named(ctx, &kv.value, env_idx, name)
                    };
                    set_prop_by_name(ctx, obj_idx, &kv.key, value, env_idx);
                }
                ast::Prop::Method(m) => {
                    let kind = ast::MethodKind::Method;
                    define_literal_method(ctx, obj_idx, &m.key, &m.function, kind, env_idx);
                }
                ast::Prop::Getter(m) => {
                    let kind = ast::MethodKind::Getter;
                    define_literal_method(ctx, obj_idx, &m.key, &m.function, kind, env_idx);
                }
                ast::Prop::Setter(m) => {
                    let kind = ast::MethodKind::Setter;
                    define_literal_method(ctx, obj_idx, &m.key, &m.function, kind, env_idx);
                }
                ast::Prop::Assign(_) => throw_unsupported("invalid object literal property"),
            },
        }
    }
    let obj = root_get(obj_idx);
    roots_truncate(obj_idx);
    obj
}

/// A method or accessor of an object literal, which is its home object.
fn define_literal_method(
    ctx: &Ctx,
    obj_idx: usize,
    key: &ast::PropName,
    function: &ast::Function,
    kind: ast::MethodKind,
    env_idx: usize,
) {
    let key_idx = root_push(class::eval_property_key(ctx, key, env_idx));
    let scope_idx = if super::scan::mentions_super(function) {
        class::home_scope(env_idx, root_get(obj_idx))
    } else {
        env_idx
    };
    class::define_method(ctx, (obj_idx, key_idx), function, kind, true, scope_idx);
    roots_truncate(key_idx);
}

fn set_prop_by_name(ctx: &Ctx, obj_idx: usize, key: &ast::PropName, value: f64, env_idx: usize) {
    let value_idx = root_push(value);
    match key {
        ast::PropName::Ident(i) => {
            bridge::set_member(root_get(obj_idx), &i.sym, root_get(value_idx))
        }
        ast::PropName::Str(s) => bridge::set_member(
            root_get(obj_idx),
            &String::from_utf8_lossy(s.value.as_bytes()),
            root_get(value_idx),
        ),
        ast::PropName::Num(n) => {
            let k = bridge::make_number(n.value);
            bridge::set_index(root_get(obj_idx), k, root_get(value_idx), false);
        }
        ast::PropName::Computed(c) => {
            let k = eval_expr(ctx, &c.expr, env_idx);
            let k_idx = root_push(k);
            bridge::set_index(
                root_get(obj_idx),
                root_get(k_idx),
                root_get(value_idx),
                false,
            );
            roots_truncate(k_idx);
        }
        ast::PropName::BigInt(n) => {
            bridge::set_member(root_get(obj_idx), &n.value.to_string(), root_get(value_idx))
        }
    }
    roots_truncate(value_idx);
}

// ── unary / update ─────────────────────────────────────────────────────────

fn eval_unary(ctx: &Ctx, u: &ast::UnaryExpr, env_idx: usize) -> f64 {
    use ast::UnaryOp::*;
    match u.op {
        TypeOf => {
            // `typeof missingIdent` must not throw.
            if let ast::Expr::Ident(i) = u.arg.as_ref()
                && !env::is_bound(root_get(env_idx), &i.sym)
                && !global_has_own(ctx, &i.sym)
            {
                let special = matches!(&*i.sym, "undefined" | "NaN" | "Infinity" | "globalThis");
                if !special {
                    return bridge::make_string("undefined");
                }
            }
            let v = eval_expr(ctx, &u.arg, env_idx);
            bridge::typeof_value(v)
        }
        Bang => {
            let v = eval_expr(ctx, &u.arg, env_idx);
            bridge::boolean(!bridge::truthy(v))
        }
        Minus => {
            let v = eval_expr(ctx, &u.arg, env_idx);
            // SAFETY: a live value.
            unsafe { crate::value::dynamic_arith::js_dynamic_neg(v) }
        }
        Plus => {
            let v = eval_expr(ctx, &u.arg, env_idx);
            bridge::make_number(bridge::to_number(v))
        }
        Tilde => {
            let v = eval_expr(ctx, &u.arg, env_idx);
            // SAFETY: a live value.
            unsafe { crate::value::dynamic_arith::js_dynamic_bitnot(v) }
        }
        Void => {
            let _ = eval_expr(ctx, &u.arg, env_idx);
            bridge::undefined()
        }
        Delete => match u.arg.as_ref() {
            ast::Expr::Member(m) => {
                let (obj_idx, key_idx) = eval_member_parts(ctx, m, env_idx);
                let deleted = bridge::delete_index(root_get(obj_idx), root_get(key_idx));
                roots_truncate(obj_idx);
                bridge::boolean(deleted)
            }
            ast::Expr::SuperProp(_) => {
                bridge::throw_reference_error("Unsupported reference to 'super'")
            }
            _ => {
                let _ = eval_expr(ctx, &u.arg, env_idx);
                bridge::boolean(true)
            }
        },
    }
}

fn eval_update(ctx: &Ctx, u: &ast::UpdateExpr, env_idx: usize) -> f64 {
    let base = super::roots_len();
    let target = Reference::of_expr(ctx, &u.arg, env_idx);
    let current = target.get(ctx, env_idx);
    // SAFETY: live values here and below.
    let old_idx = root_push(unsafe { crate::value::js_to_numeric(current) });
    let one = if crate::value::JSValue::from_bits(root_get(old_idx).to_bits()).is_bigint() {
        bridge::make_bigint("1")
    } else {
        1.0
    };
    let new = unsafe {
        match u.op {
            ast::UpdateOp::PlusPlus => {
                crate::value::js_dynamic_string_or_number_add(root_get(old_idx), one)
            }
            ast::UpdateOp::MinusMinus => crate::value::js_dynamic_sub(root_get(old_idx), one),
        }
    };
    let new_idx = root_push(new);
    target.set(ctx, root_get(new_idx), env_idx);
    let result = root_get(if u.prefix { new_idx } else { old_idx });
    roots_truncate(base);
    result
}

// ── binary ─────────────────────────────────────────────────────────────────

fn eval_binary(ctx: &Ctx, b: &ast::BinExpr, env_idx: usize) -> f64 {
    use ast::BinaryOp::*;
    // Short-circuit forms first.
    match b.op {
        LogicalAnd => {
            let l = eval_expr(ctx, &b.left, env_idx);
            if !bridge::truthy(l) {
                return l;
            }
            return eval_expr(ctx, &b.right, env_idx);
        }
        LogicalOr => {
            let l = eval_expr(ctx, &b.left, env_idx);
            if bridge::truthy(l) {
                return l;
            }
            return eval_expr(ctx, &b.right, env_idx);
        }
        NullishCoalescing => {
            let l = eval_expr(ctx, &b.left, env_idx);
            if !bridge::is_nullish(l) {
                return l;
            }
            return eval_expr(ctx, &b.right, env_idx);
        }
        _ => {}
    }
    if let ast::Expr::PrivateName(name) = b.left.as_ref() {
        let object = eval_expr(ctx, &b.right, env_idx);
        return bridge::boolean(class::private_in(object, name, env_idx));
    }
    let l = eval_expr(ctx, &b.left, env_idx);
    let l_idx = root_push(l);
    let r = eval_expr(ctx, &b.right, env_idx);
    let r_idx = root_push(r);
    let l = root_get(l_idx);
    let r = root_get(r_idx);
    let result = match b.op {
        Add => unsafe { crate::value::js_dynamic_string_or_number_add(l, r) },
        Sub => unsafe { crate::value::js_dynamic_sub(l, r) },
        Mul => unsafe { crate::value::js_dynamic_mul(l, r) },
        Div => unsafe { crate::value::js_dynamic_div(l, r) },
        Mod => unsafe { crate::value::js_dynamic_mod(l, r) },
        Exp => unsafe { crate::value::js_dynamic_pow(l, r) },
        BitAnd => unsafe { crate::value::js_dynamic_bitand(l, r) },
        BitOr => unsafe { crate::value::js_dynamic_bitor(l, r) },
        BitXor => unsafe { crate::value::js_dynamic_bitxor(l, r) },
        LShift => unsafe { crate::value::js_dynamic_shl(l, r) },
        RShift => unsafe { crate::value::js_dynamic_shr(l, r) },
        ZeroFillRShift => unsafe { crate::value::js_dynamic_ushr(l, r) },
        EqEq => bridge::boolean(bridge::loose_equals(l, r)),
        NotEq => bridge::boolean(!bridge::loose_equals(l, r)),
        EqEqEq => bridge::boolean(bridge::strict_equals(l, r)),
        NotEqEq => bridge::boolean(!bridge::strict_equals(l, r)),
        Lt => bridge::boolean(bridge::compare(l, r) == -1),
        LtEq => bridge::boolean(matches!(bridge::compare(l, r), -1 | 0)),
        Gt => bridge::boolean(bridge::compare(l, r) == 1),
        GtEq => bridge::boolean(matches!(bridge::compare(l, r), 0 | 1)),
        In => bridge::boolean(bridge::in_operator(l, r)),
        InstanceOf => bridge::boolean(bridge::instanceof(l, r)),
        LogicalAnd | LogicalOr | NullishCoalescing => unreachable!(),
    };
    roots_truncate(l_idx);
    result
}

// ── member access ──────────────────────────────────────────────────────────

/// Evaluate a member expression's object + key; returns rooted indices
/// (object, key). Caller truncates from the object index.
fn eval_member_parts(ctx: &Ctx, m: &ast::MemberExpr, env_idx: usize) -> (usize, usize) {
    let obj = eval_expr(ctx, &m.obj, env_idx);
    let obj_idx = root_push(obj);
    let key = match &m.prop {
        ast::MemberProp::Ident(i) => bridge::make_string(&i.sym),
        ast::MemberProp::Computed(c) => eval_expr(ctx, &c.expr, env_idx),
        ast::MemberProp::PrivateName(_) => {
            bridge::throw_syntax_error("Private fields can not be deleted")
        }
    };
    let key_idx = root_push(key);
    (obj_idx, key_idx)
}

fn eval_member(ctx: &Ctx, m: &ast::MemberExpr, env_idx: usize) -> f64 {
    let obj = eval_expr(ctx, &m.obj, env_idx);
    if let ast::MemberProp::Ident(name) = &m.prop {
        return bridge::get_member(obj, &name.sym);
    }
    let obj_idx = root_push(obj);
    let value = member_value(ctx, obj_idx, &m.prop, env_idx);
    roots_truncate(obj_idx);
    value
}

fn member_value(ctx: &Ctx, obj_idx: usize, prop: &ast::MemberProp, env_idx: usize) -> f64 {
    match prop {
        ast::MemberProp::Ident(name) => bridge::get_member(root_get(obj_idx), &name.sym),
        ast::MemberProp::Computed(key) => {
            let key_idx = root_push(eval_expr(ctx, &key.expr, env_idx));
            let value = bridge::get_index(root_get(obj_idx), root_get(key_idx));
            roots_truncate(key_idx);
            value
        }
        ast::MemberProp::PrivateName(name) => private_get(obj_idx, name, env_idx),
    }
}

fn eval_opt_chain(ctx: &Ctx, chain: &ast::OptChainExpr, env_idx: usize) -> f64 {
    let base = super::roots_len();
    let value = eval_chain_link(ctx, chain, env_idx)
        .map_or_else(bridge::undefined, |(value, _)| root_get(value));
    roots_truncate(base);
    value
}

/// The value of a chain and the `this` a call of it receives, as roots; `None`
/// when a `?.` found nothing, which ends the whole chain.
fn eval_chain_link(ctx: &Ctx, chain: &ast::OptChainExpr, env_idx: usize) -> Option<(usize, usize)> {
    match chain.base.as_ref() {
        ast::OptChainBase::Member(m) => {
            let (obj_idx, _) = eval_chain_part(ctx, &m.obj, env_idx)?;
            if chain.optional && bridge::is_nullish(root_get(obj_idx)) {
                return None;
            }
            Some((
                root_push(member_value(ctx, obj_idx, &m.prop, env_idx)),
                obj_idx,
            ))
        }
        ast::OptChainBase::Call(call) => {
            if !chain.optional
                && let Some((obj, prop, optional)) = chain_member(&call.callee)
            {
                let (obj_idx, _) = eval_chain_part(ctx, obj, env_idx)?;
                if optional && bridge::is_nullish(root_get(obj_idx)) {
                    return None;
                }
                let result = call_member(ctx, obj_idx, prop, &call.args, env_idx, None);
                return Some((root_push(result), root_push(bridge::undefined())));
            }
            let (callee_idx, this_idx) = eval_chain_part(ctx, &call.callee, env_idx)?;
            if chain.optional && bridge::is_nullish(root_get(callee_idx)) {
                return None;
            }
            let codegen_blocked =
                !ctx.strings_allowed && is_string_codegen_callee(ctx, root_get(callee_idx));
            let by_name = calls_by_name(ctx, &call.callee, env_idx);
            let args = eval_args(ctx, &call.args, env_idx);
            if codegen_blocked {
                bridge::throw_eval_error(
                    "Code generation from strings disallowed for this context",
                );
            }
            mark_by_name(by_name, root_get(callee_idx), &args);
            let result = call_with_args(root_get(callee_idx), root_get(this_idx), &args);
            Some((root_push(result), root_push(bridge::undefined())))
        }
    }
}

/// `a.b` or `a?.b` of a chain: its object, its property, whether `?.`.
fn chain_member(expr: &ast::Expr) -> Option<(&ast::Expr, &ast::MemberProp, bool)> {
    match expr {
        ast::Expr::Member(m) => Some((&m.obj, &m.prop, false)),
        ast::Expr::OptChain(chain) => match chain.base.as_ref() {
            ast::OptChainBase::Member(m) => Some((&m.obj, &m.prop, chain.optional)),
            ast::OptChainBase::Call(_) => None,
        },
        _ => None,
    }
}

fn eval_chain_part(ctx: &Ctx, expr: &ast::Expr, env_idx: usize) -> Option<(usize, usize)> {
    match expr {
        ast::Expr::OptChain(chain) => eval_chain_link(ctx, chain, env_idx),
        ast::Expr::Member(m) => {
            let obj_idx = root_push(eval_expr(ctx, &m.obj, env_idx));
            Some((
                root_push(member_value(ctx, obj_idx, &m.prop, env_idx)),
                obj_idx,
            ))
        }
        ast::Expr::SuperProp(prop) => {
            let (this_idx, base_idx, key_idx) = super_reference(ctx, prop, env_idx);
            Some((root_push(super_get(this_idx, base_idx, key_idx)), this_idx))
        }
        other => {
            let (value, this) = eval_call_callee(ctx, other, env_idx);
            let value_idx = root_push(value);
            Some((value_idx, root_push(this)))
        }
    }
}

// ── assignment ─────────────────────────────────────────────────────────────

/// An assignment target whose parts are evaluated, once and before the
/// assigned value. The indices are roots.
enum Reference<'a> {
    Ident(&'a str),
    Member {
        obj_idx: usize,
        key_idx: usize,
    },
    Private {
        obj_idx: usize,
        name: &'a ast::PrivateName,
    },
    Super {
        this_idx: usize,
        base_idx: usize,
        key_idx: usize,
    },
}

impl<'a> Reference<'a> {
    /// Leaves its roots on the stack; the caller truncates.
    fn of_expr(ctx: &Ctx, expr: &'a ast::Expr, env_idx: usize) -> Self {
        match expr {
            ast::Expr::Ident(name) => Self::Ident(&name.sym),
            ast::Expr::Member(member) => Self::of_member(ctx, member, env_idx),
            ast::Expr::SuperProp(prop) => Self::of_super(ctx, prop, env_idx),
            ast::Expr::Paren(p) => Self::of_expr(ctx, &p.expr, env_idx),
            _ => throw_unsupported("assignment to this expression form"),
        }
    }

    fn of_target(ctx: &Ctx, target: &'a ast::SimpleAssignTarget, env_idx: usize) -> Self {
        match target {
            ast::SimpleAssignTarget::Ident(name) => Self::Ident(&name.id.sym),
            ast::SimpleAssignTarget::Member(member) => Self::of_member(ctx, member, env_idx),
            ast::SimpleAssignTarget::SuperProp(prop) => Self::of_super(ctx, prop, env_idx),
            ast::SimpleAssignTarget::Paren(p) => Self::of_expr(ctx, &p.expr, env_idx),
            _ => throw_unsupported("assignment to this target form"),
        }
    }

    fn of_member(ctx: &Ctx, member: &'a ast::MemberExpr, env_idx: usize) -> Self {
        if let ast::MemberProp::PrivateName(name) = &member.prop {
            let obj_idx = root_push(eval_expr(ctx, &member.obj, env_idx));
            return Self::Private { obj_idx, name };
        }
        let (obj_idx, key_idx) = eval_member_parts(ctx, member, env_idx);
        Self::Member { obj_idx, key_idx }
    }

    fn of_super(ctx: &Ctx, prop: &'a ast::SuperPropExpr, env_idx: usize) -> Self {
        let (this_idx, base_idx, key_idx) = super_reference(ctx, prop, env_idx);
        Self::Super {
            this_idx,
            base_idx,
            key_idx,
        }
    }

    fn get(&self, ctx: &Ctx, env_idx: usize) -> f64 {
        match *self {
            Self::Ident(name) => eval_ident(ctx, name, env_idx),
            Self::Member { obj_idx, key_idx } => read_member(obj_idx, key_idx),
            Self::Private { obj_idx, name } => private_get(obj_idx, name, env_idx),
            Self::Super {
                this_idx,
                base_idx,
                key_idx,
            } => super_get(this_idx, base_idx, key_idx),
        }
    }

    fn set(&self, ctx: &Ctx, value: f64, env_idx: usize) {
        match *self {
            Self::Ident(name) => env::assign(root_get(env_idx), name, value, ctx.strict),
            Self::Member { obj_idx, key_idx } => {
                bridge::set_index(root_get(obj_idx), root_get(key_idx), value, ctx.strict);
            }
            Self::Private { obj_idx, name } => {
                let value_idx = root_push(value);
                private_set(obj_idx, name, value_idx, env_idx);
                roots_truncate(value_idx);
            }
            Self::Super {
                this_idx,
                base_idx,
                key_idx,
            } => super_set(this_idx, base_idx, key_idx, value),
        }
    }
}

/// `object[key]` of two roots; a string key reads as `object.key` does.
fn read_member(obj_idx: usize, key_idx: usize) -> f64 {
    match bridge::read_string(root_get(key_idx)) {
        Some(name) => bridge::get_member(root_get(obj_idx), &name),
        None => bridge::get_index(root_get(obj_idx), root_get(key_idx)),
    }
}

fn eval_assign(ctx: &Ctx, a: &ast::AssignExpr, env_idx: usize) -> f64 {
    use ast::AssignOp;
    let base = super::roots_len();
    let target = match &a.left {
        ast::AssignTarget::Simple(target) => Reference::of_target(ctx, target, env_idx),
        ast::AssignTarget::Pat(pat) => {
            let value_idx = root_push(eval_expr(ctx, &a.right, env_idx));
            // Bound from the tree itself: the functions and templates in it
            // are known by their address.
            let value = root_get(value_idx);
            match pat {
                ast::AssignTargetPat::Array(a) => {
                    super::iterate::bind_array_pattern(ctx, a, value, env_idx, false);
                }
                ast::AssignTargetPat::Object(o) => {
                    super::iterate::bind_object_pattern(ctx, o, value, env_idx, false);
                }
                ast::AssignTargetPat::Invalid(_) => throw_unsupported("invalid assignment pattern"),
            }
            let value = root_get(value_idx);
            roots_truncate(base);
            return value;
        }
    };
    let rhs = || match target {
        Reference::Ident(name) => eval_named(ctx, &a.right, env_idx, name),
        _ => eval_expr(ctx, &a.right, env_idx),
    };
    let value = match a.op {
        AssignOp::Assign => rhs(),
        // Logical assignment short-circuits before evaluating the RHS.
        AssignOp::AndAssign | AssignOp::OrAssign | AssignOp::NullishAssign => {
            let current = target.get(ctx, env_idx);
            let should_assign = match a.op {
                AssignOp::AndAssign => bridge::truthy(current),
                AssignOp::OrAssign => !bridge::truthy(current),
                _ => bridge::is_nullish(current),
            };
            if !should_assign {
                roots_truncate(base);
                return current;
            }
            rhs()
        }
        // Compound: read-modify-write.
        _ => {
            let current_idx = root_push(target.get(ctx, env_idx));
            let rhs_idx = root_push(eval_expr(ctx, &a.right, env_idx));
            compound_value(a.op, root_get(current_idx), root_get(rhs_idx))
        }
    };
    let value_idx = root_push(value);
    target.set(ctx, root_get(value_idx), env_idx);
    let value = root_get(value_idx);
    roots_truncate(base);
    value
}

fn compound_value(op: ast::AssignOp, l: f64, r: f64) -> f64 {
    use ast::AssignOp;
    match op {
        AssignOp::AddAssign => unsafe { crate::value::js_dynamic_string_or_number_add(l, r) },
        AssignOp::SubAssign => unsafe { crate::value::js_dynamic_sub(l, r) },
        AssignOp::MulAssign => unsafe { crate::value::js_dynamic_mul(l, r) },
        AssignOp::DivAssign => unsafe { crate::value::js_dynamic_div(l, r) },
        AssignOp::ModAssign => unsafe { crate::value::js_dynamic_mod(l, r) },
        AssignOp::ExpAssign => unsafe { crate::value::js_dynamic_pow(l, r) },
        AssignOp::BitAndAssign => unsafe { crate::value::js_dynamic_bitand(l, r) },
        AssignOp::BitOrAssign => unsafe { crate::value::js_dynamic_bitor(l, r) },
        AssignOp::BitXorAssign => unsafe { crate::value::js_dynamic_bitxor(l, r) },
        AssignOp::LShiftAssign => unsafe { crate::value::js_dynamic_shl(l, r) },
        AssignOp::RShiftAssign => unsafe { crate::value::js_dynamic_shr(l, r) },
        AssignOp::ZeroFillRShiftAssign => unsafe { crate::value::js_dynamic_ushr(l, r) },
        _ => unreachable!("plain and logical assignment combine nothing"),
    }
}

/// Destructuring assignment to an expression target.
pub(crate) fn assign_to_target_expr(ctx: &Ctx, e: &ast::Expr, value: f64, env_idx: usize) {
    let value_idx = root_push(value);
    let target = Reference::of_expr(ctx, e, env_idx);
    target.set(ctx, root_get(value_idx), env_idx);
    roots_truncate(value_idx);
}

// ── calls ──────────────────────────────────────────────────────────────────

pub(super) fn eval_args(ctx: &Ctx, args: &[ast::ExprOrSpread], env_idx: usize) -> Vec<f64> {
    // Evaluate every argument into rooted slots, then snapshot right before
    // the call (no allocation between the snapshot reads and the dispatch).
    let base = super::roots_len();
    let mut idxs = Vec::with_capacity(args.len());
    for a in args {
        if a.spread.is_some() {
            // Collected first: an iterator's own roots end with the iteration.
            let list_idx = root_push(bridge::array_new());
            let src = eval_expr(ctx, &a.expr, env_idx);
            super::iterate::for_each(src, |value| {
                bridge::array_push_rooted(list_idx, value);
                None::<()>
            });
            for i in 0..bridge::array_length(root_get(list_idx)) {
                idxs.push(root_push(bridge::array_get(root_get(list_idx), i)));
            }
        } else {
            let v = eval_expr(ctx, &a.expr, env_idx);
            idxs.push(root_push(v));
        }
    }
    let snapshot: Vec<f64> = idxs.iter().map(|&i| root_get(i)).collect();
    let _ = base;
    snapshot
}

/// Whether a call of `callee` would make code of a string where that is off.
/// It allocates: asked before the arguments are evaluated, which are no roots.
pub(super) fn codegen_blocked(ctx: &Ctx, callee: f64) -> bool {
    !ctx.strings_allowed && is_string_codegen_callee(ctx, callee)
}

/// Call the value at `callee_idx` with the arguments `args` evaluates.
pub(super) fn call_value(
    ctx: &Ctx,
    callee_idx: usize,
    this_idx: usize,
    args: impl FnOnce() -> Vec<f64>,
) -> f64 {
    let blocked = codegen_blocked(ctx, root_get(callee_idx));
    let args = args();
    if blocked {
        throw_codegen_blocked();
    }
    call_with_args(root_get(callee_idx), root_get(this_idx), &args)
}

pub(super) fn throw_codegen_blocked() -> ! {
    bridge::throw_eval_error("Code generation from strings disallowed for this context")
}

fn call_with_args(callee: f64, this: f64, args: &[f64]) -> f64 {
    // The runtime's call answers a call of nothing with `undefined`.
    if bridge::is_nullish(callee) {
        bridge::throw_type_error("value is not a function");
    }
    bridge::call_function(callee, this, args)
}

/// R-INTERP-NS: a method call on a function or a protected holder
/// (`Object.defineProperty(..)`, `Reflect.set(..)`, `Math.__defineGetter__(..)`)
/// reads its callee first and calls it as a value, so the callee word names
/// the built-in the interpreter calls (`bridge::call_function`).
fn resolves_callee_first(base: f64) -> bool {
    crate::object::value_is_callable(base)
        // SAFETY: a live operand.
        || unsafe { crate::object::builtin_proto::interp_protected_holder(base) } != 0
}

/// Whether every member of `base` is read and called as a value.
fn calls_member_as_value(ctx: &Ctx, base: f64) -> bool {
    (!ctx.strings_allowed
        && (crate::object::js_value_is_heap_object(base)
            || crate::object::class_value::class_ref_word(base.to_bits()).is_some()))
        || resolves_callee_first(base)
}

/// Whether a member that was read before the arguments ran is called as that
/// value. A built-in one of a primitive or of a native object is called by its
/// name: it is no value of its own on every such receiver.
fn calls_as_value(callee: f64, receiver: f64) -> bool {
    bridge::is_ordinary_object(receiver)
        || (crate::object::value_is_callable(callee)
            && (crate::proxy_hooks::proxy_is_proxy(receiver) != 0
                || !crate::builtin_write_guard::is_builtin_function(callee)))
}

/// Call the member `name` that was read as `callee`.
fn call_read_member(callee: f64, receiver: f64, name: &str, args: &[f64]) -> f64 {
    if bridge::is_ordinary_object(receiver) && !crate::object::value_is_callable(callee) {
        bridge::throw_type_error(&format!("{name} is not a function"));
    }
    call_with_args(callee, receiver, args)
}

/// Whether evaluating the arguments can change what a member read before them
/// gives, or be seen to happen before it.
fn args_run_code(args: &[ast::ExprOrSpread]) -> bool {
    use ast::Expr::{Arrow, Fn, Ident, Lit, This};
    args.iter().any(|arg| {
        arg.spread.is_some()
            || !matches!(&*arg.expr, Arrow(_) | Fn(_) | Ident(_) | Lit(_) | This(_))
    })
}

fn is_string_codegen_callee(ctx: &Ctx, callee: f64) -> bool {
    let scope = crate::gc::RuntimeHandleScope::new();
    let callee = scope.root_nanbox_f64(callee);
    ["eval", "Function"].into_iter().any(|name| {
        bridge::get_member(root_get(ctx.intrinsics_idx), name).to_bits()
            == callee.get_nanbox_f64().to_bits()
    })
}

/// Is this a call by the name `Function` in a text that runs? It may run what a
/// marked call may (`crate::text_rule`). Asked before the arguments are
/// evaluated: they are no roots, and the scope chain can call hooks.
fn calls_by_name(ctx: &Ctx, callee: &ast::Expr, env_idx: usize) -> bool {
    crate::text_rule::is_set()
        && matches!(callee, ast::Expr::Ident(name) if name.sym == "Function")
        && env::is_global(root_get(env_idx), "Function", root_get(ctx.global_idx))
}

fn mark_by_name(by_name: bool, callee: f64, args: &[f64]) {
    if by_name && let Some(text) = args.last() {
        crate::text_rule::js_text_mark(callee, *text);
    }
}

fn is_wasm_namespace(ctx: &Ctx, value: f64) -> bool {
    let scope = crate::gc::RuntimeHandleScope::new();
    let value = scope.root_nanbox_f64(value);
    bridge::get_member(root_get(ctx.intrinsics_idx), "WebAssembly").to_bits()
        == value.get_nanbox_f64().to_bits()
}

fn is_wasm_module_constructor(ctx: &Ctx, callee: f64) -> bool {
    let scope = crate::gc::RuntimeHandleScope::new();
    let callee = scope.root_nanbox_f64(callee);
    let namespace = scope.root_nanbox_f64(bridge::get_member(
        root_get(ctx.intrinsics_idx),
        "WebAssembly",
    ));
    bridge::get_member(namespace.get_nanbox_f64(), "Module").to_bits()
        == callee.get_nanbox_f64().to_bits()
}

fn attach_realm_static_result(ctx: &Ctx, receiver: f64, method: &str, result: f64) -> f64 {
    // The realm's constructors are read by name only for a result they can own.
    let is_promise = crate::promise::js_value_is_promise(result) != 0;
    let is_descriptor = method == "getOwnPropertyDescriptor" && !bridge::is_undefined(result);
    if !is_promise && !is_descriptor {
        return result;
    }
    let scope = crate::gc::RuntimeHandleScope::new();
    let receiver = scope.root_nanbox_f64(receiver);
    let result = scope.root_nanbox_f64(result);
    let promise_ctor = bridge::get_member(root_get(ctx.intrinsics_idx), "Promise");
    if receiver.get_nanbox_f64().to_bits() == promise_ctor.to_bits() && is_promise {
        return bridge::attach_intrinsic_prototype(
            result.get_nanbox_f64(),
            root_get(ctx.intrinsics_idx),
            "Promise",
        );
    }
    let object_ctor = bridge::get_member(root_get(ctx.intrinsics_idx), "Object");
    if receiver.get_nanbox_f64().to_bits() == object_ctor.to_bits() && is_descriptor {
        return bridge::attach_intrinsic_prototype(
            result.get_nanbox_f64(),
            root_get(ctx.intrinsics_idx),
            "Object",
        );
    }
    result.get_nanbox_f64()
}

/// Call the method `prop` of the value at `obj_idx`; its roots end here.
/// `read` is the member when it was read already: it is read once.
pub(super) fn call_member(
    ctx: &Ctx,
    obj_idx: usize,
    prop: &ast::MemberProp,
    args: &[ast::ExprOrSpread],
    env_idx: usize,
    read: Option<usize>,
) -> f64 {
    match prop {
        ast::MemberProp::Ident(i) => {
            let name = i.sym.to_string();
            if bridge::is_nullish(root_get(obj_idx)) {
                bridge::throw_type_error(&format!(
                    "Cannot read properties of {} (reading '{name}')",
                    if bridge::is_undefined(root_get(obj_idx)) {
                        "undefined"
                    } else {
                        "null"
                    }
                ));
            }
            let by_value = calls_member_as_value(ctx, root_get(obj_idx));
            let callee_idx = read.or_else(|| {
                (by_value || args_run_code(args))
                    .then(|| root_push(bridge::get_member(root_get(obj_idx), &name)))
            });
            let codegen_blocked = !ctx.strings_allowed
                && ((name == "constructor" && crate::object::value_is_callable(root_get(obj_idx)))
                    || callee_idx.is_some_and(|idx| is_string_codegen_callee(ctx, root_get(idx))));
            let wasm_codegen_blocked = !ctx.wasm_allowed
                && matches!(
                    name.as_str(),
                    "compile" | "compileStreaming" | "instantiate" | "instantiateStreaming"
                )
                && is_wasm_namespace(ctx, root_get(obj_idx));
            let args = eval_args(ctx, args, env_idx);
            if codegen_blocked {
                bridge::throw_eval_error(
                    "Code generation from strings disallowed for this context",
                );
            }
            if wasm_codegen_blocked
                && !(name == "instantiate"
                    && args
                        .first()
                        .is_some_and(|value| crate::object::is_registered_wasm_module(*value)))
            {
                let result = bridge::wasm_codegen_rejection(&format!("WebAssembly.{name}"));
                roots_truncate(obj_idx);
                return result;
            }
            let receiver = root_get(obj_idx);
            let callee = callee_idx
                .map(root_get)
                .filter(|callee| by_value || calls_as_value(*callee, receiver));
            let result = match callee {
                Some(callee) => call_read_member(callee, receiver, &name, &args),
                None => bridge::call_method(receiver, &name, &args),
            };
            let result = attach_realm_static_result(ctx, receiver, &name, result);
            roots_truncate(obj_idx);
            result
        }
        ast::MemberProp::Computed(comp) => {
            let key = eval_expr(ctx, &comp.expr, env_idx);
            let key_idx = root_push(key);
            let by_value = calls_member_as_value(ctx, root_get(obj_idx));
            let reads = read.is_none() && (by_value || args_run_code(args));
            if reads && !bridge::is_nullish(root_get(obj_idx)) {
                // SAFETY: a live operand. It is converted once.
                let key = unsafe { crate::object::js_to_property_key(root_get(key_idx)) };
                super::root_set(key_idx, key);
            }
            let callee_idx = read.or_else(|| {
                reads.then(|| root_push(bridge::get_index(root_get(obj_idx), root_get(key_idx))))
            });
            let codegen_blocked = !ctx.strings_allowed
                && callee_idx.is_some_and(|idx| is_string_codegen_callee(ctx, root_get(idx)));
            let method = bridge::read_string(root_get(key_idx)).unwrap_or_default();
            let wasm_codegen_blocked = !ctx.wasm_allowed
                && matches!(
                    method.as_str(),
                    "compile" | "compileStreaming" | "instantiate" | "instantiateStreaming"
                )
                && is_wasm_namespace(ctx, root_get(obj_idx));
            let args = eval_args(ctx, args, env_idx);
            if codegen_blocked {
                bridge::throw_eval_error(
                    "Code generation from strings disallowed for this context",
                );
            }
            if wasm_codegen_blocked
                && !(method == "instantiate"
                    && args
                        .first()
                        .is_some_and(|value| crate::object::is_registered_wasm_module(*value)))
            {
                let result = bridge::wasm_codegen_rejection(&format!("WebAssembly.{method}"));
                roots_truncate(obj_idx);
                return result;
            }
            let receiver = root_get(obj_idx);
            let callee = callee_idx
                .map(root_get)
                .filter(|callee| by_value || calls_as_value(*callee, receiver));
            let result = match callee {
                Some(callee) => call_read_member(callee, receiver, &method, &args),
                None => bridge::call_method_value(receiver, root_get(key_idx), &args),
            };
            let result = attach_realm_static_result(ctx, receiver, &method, result);
            roots_truncate(obj_idx);
            result
        }
        ast::MemberProp::PrivateName(name) => {
            let callee_idx = read.unwrap_or_else(|| root_push(private_get(obj_idx, name, env_idx)));
            let result = call_value(ctx, callee_idx, obj_idx, || eval_args(ctx, args, env_idx));
            roots_truncate(obj_idx);
            result
        }
    }
}

fn eval_call(ctx: &Ctx, c: &ast::CallExpr, env_idx: usize) -> f64 {
    let callee = match &c.callee {
        ast::Callee::Expr(e) => e,
        ast::Callee::Super(_) => return class::super_call(ctx, &c.args, env_idx),
        ast::Callee::Import(_) => throw_unsupported("dynamic import in interpreted code"),
    };
    if let ast::Expr::Ident(ident) = callee.as_ref()
        && ident.sym.as_ref() == "eval"
    {
        let resolved = eval_ident(ctx, "eval", env_idx);
        let resolved_idx = root_push(resolved);
        let intrinsic_eval = bridge::get_member(root_get(ctx.intrinsics_idx), "eval");
        if root_get(resolved_idx).to_bits() != intrinsic_eval.to_bits() {
            roots_truncate(resolved_idx);
        } else {
            let args = eval_args(ctx, &c.args, env_idx);
            let source = args.first().copied().unwrap_or_else(bridge::undefined);
            let Some(source) = bridge::read_string(source) else {
                roots_truncate(resolved_idx);
                return source;
            };
            if !ctx.strings_allowed {
                bridge::throw_eval_error(
                    "Code generation from strings disallowed for this context",
                );
            }
            if crate::text_rule::is_set()
                && !env::is_global(root_get(env_idx), "eval", root_get(ctx.global_idx))
            {
                crate::text_rule::enter().check_eval(&source);
            }
            let result = super::eval_direct_in(&source, ctx, env_idx);
            roots_truncate(resolved_idx);
            return result;
        }
    }
    match callee.as_ref() {
        // `obj.m(args)` / `obj[k](args)`: route through the runtime's method
        // dispatch so builtin prototypes work and `this` binds to the
        // receiver — for host closures AND interpreted closures alike.
        ast::Expr::Member(m) => {
            let obj_idx = root_push(eval_expr(ctx, &m.obj, env_idx));
            call_member(ctx, obj_idx, &m.prop, &c.args, env_idx, None)
        }
        ast::Expr::SuperProp(prop) => class::super_method_call(ctx, prop, &c.args, env_idx),
        // Plain call: resolve the callee value, dispatch with this=undefined,
        // or the binding object when a `with` environment resolved it.
        other => {
            let (callee_value, this) = eval_call_callee(ctx, other, env_idx);
            let callee_idx = root_push(callee_value);
            let this_idx = root_push(this);
            let codegen_blocked =
                !ctx.strings_allowed && is_string_codegen_callee(ctx, root_get(callee_idx));
            let by_name = calls_by_name(ctx, other, env_idx);
            let args = eval_args(ctx, &c.args, env_idx);
            if codegen_blocked {
                bridge::throw_eval_error(
                    "Code generation from strings disallowed for this context",
                );
            }
            mark_by_name(by_name, root_get(callee_idx), &args);
            let result = call_with_args(root_get(callee_idx), root_get(this_idx), &args);
            roots_truncate(callee_idx);
            result
        }
    }
}

/// Resolve a non-member callee. Identifier callees get targeted fallbacks for
/// a few universal globals in case the compiled binary's `globalThis` bag
/// doesn't carry them as callable values.
fn eval_call_callee(ctx: &Ctx, e: &ast::Expr, env_idx: usize) -> (f64, f64) {
    if let ast::Expr::Ident(i) = e {
        let name: &str = &i.sym;
        if let Some(resolved) = env::lookup_with_this(root_get(env_idx), name) {
            return resolved;
        }
        let global =
            bridge::global_lookup(root_get(ctx.global_idx), root_get(ctx.intrinsics_idx), name);
        if !bridge::is_undefined(global) {
            return (global, bridge::undefined());
        }
        // The generated-code corpus leans on these; if the global bag lacks
        // them as first-class closures, give the interpreter native
        // equivalents rather than failing the whole validator.
        match name {
            "isNaN" | "isFinite" | "String" | "Number" | "Boolean" => {
                bridge::throw_reference_error(&format!(
                    "{name} is not available as a callable global in this binary \
                     (perry runtime interpreter, #6559)"
                ))
            }
            _ => bridge::throw_reference_error(&format!("{name} is not defined")),
        }
    } else if let ast::Expr::Paren(p) = e {
        // `(f)()` keeps the reference, so a `with` binding stays the receiver.
        eval_call_callee(ctx, &p.expr, env_idx)
    } else if matches!(e, ast::Expr::Member(_) | ast::Expr::OptChain(_)) {
        // `(a.b)()` keeps the receiver too.
        let base = super::roots_len();
        let parts = eval_chain_part(ctx, e, env_idx);
        let parts = parts.map(|(value, this)| (root_get(value), root_get(this)));
        roots_truncate(base);
        parts.unwrap_or_else(|| (bridge::undefined(), bridge::undefined()))
    } else {
        (eval_expr(ctx, e, env_idx), bridge::undefined())
    }
}

/// `` tag`text ${value}` ``. The strings array is one object per site and
/// defining scope of the function.
fn eval_tagged_template(ctx: &Ctx, tagged: &ast::TaggedTpl, env_idx: usize) -> f64 {
    let base = super::roots_len();
    let (tag, this) = eval_call_callee(ctx, &tagged.tag, env_idx);
    let tag_idx = root_push(tag);
    let this_idx = root_push(this);
    let strings_idx = root_push(template_object(ctx, &tagged.tpl));
    let result = call_value(ctx, tag_idx, this_idx, || {
        let mut args = vec![strings_idx];
        for value in &tagged.tpl.exprs {
            args.push(root_push(eval_expr(ctx, value, env_idx)));
        }
        args.into_iter().map(root_get).collect()
    });
    roots_truncate(base);
    result
}

fn template_object(ctx: &Ctx, tpl: &ast::Tpl) -> f64 {
    let site = std::ptr::from_ref(tpl) as usize;
    let function = super::lookup_fn(ctx.owner_fn).expect("executing function owns its AST");
    if let Some(strings) = function.templates.get(site) {
        return strings;
    }
    let base = super::roots_len();
    let cooked_idx = root_push(bridge::array_new());
    let raw_idx = root_push(bridge::array_new());
    for quasi in &tpl.quasis {
        let cooked = match &quasi.cooked {
            Some(_) => bridge::make_string(&cooked_str(quasi)),
            None => bridge::undefined(),
        };
        bridge::array_push_rooted(cooked_idx, cooked);
        bridge::array_push_rooted(raw_idx, bridge::make_string(&quasi.raw));
    }
    crate::object::js_object_freeze(root_get(raw_idx));
    let raw_key = bridge::make_string("raw");
    bridge::define_own_data(root_get(cooked_idx), raw_key, root_get(raw_idx), false);
    crate::object::js_object_freeze(root_get(cooked_idx));
    let strings = root_get(cooked_idx);
    function.templates.keep(site, strings);
    roots_truncate(base);
    strings
}

// ── new ────────────────────────────────────────────────────────────────────

fn eval_new(ctx: &Ctx, n: &ast::NewExpr, env_idx: usize) -> f64 {
    let args_ast: &[ast::ExprOrSpread] = n.args.as_deref().unwrap_or(&[]);

    // Builtin error constructors + RegExp get direct runtime paths — the
    // generated code throws `new TypeError(…)` / `new Error(…)` and builds
    // `new RegExp(p, f)`, and these must work even if the compiled binary
    // never referenced the constructors itself.
    if let ast::Expr::Ident(i) = n.callee.as_ref() {
        let name: &str = &i.sym;
        if !env::is_bound(root_get(env_idx), name) {
            let kind = match name {
                "Error" => Some(crate::error::ERROR_KIND_ERROR),
                "TypeError" => Some(crate::error::ERROR_KIND_TYPE_ERROR),
                "RangeError" => Some(crate::error::ERROR_KIND_RANGE_ERROR),
                "SyntaxError" => Some(crate::error::ERROR_KIND_SYNTAX_ERROR),
                "ReferenceError" => Some(crate::error::ERROR_KIND_REFERENCE_ERROR),
                _ => None,
            };
            if let Some(kind) = kind {
                let args = eval_args(ctx, args_ast, env_idx);
                let msg_value = args.first().copied().unwrap_or(bridge::undefined());
                let msg_idx = root_push(msg_value);
                let msg_str = if bridge::is_undefined(root_get(msg_idx)) {
                    String::new()
                } else {
                    bridge::to_rust_string(root_get(msg_idx))
                };
                let msg =
                    crate::string::js_string_from_bytes(msg_str.as_ptr(), msg_str.len() as u32);
                let err =
                    crate::error::js_error_new_kind_with_options(kind, msg, bridge::undefined());
                roots_truncate(msg_idx);
                let value = crate::value::js_nanbox_pointer(err as i64);
                return bridge::attach_intrinsic_prototype(
                    value,
                    root_get(ctx.intrinsics_idx),
                    name,
                );
            }
            if name == "RegExp" {
                let args = eval_args(ctx, args_ast, env_idx);
                let pattern = args
                    .first()
                    .map(|v| bridge::to_rust_string(*v))
                    .unwrap_or_default();
                let flags = args
                    .get(1)
                    .filter(|v| !bridge::is_undefined(**v))
                    .map(|v| bridge::to_rust_string(*v))
                    .unwrap_or_default();
                return bridge::make_regex(&pattern, &flags);
            }
        }
    }

    // General case: `new <host value>(…)` — find-my-way's `new NullObject()`
    // (the constructor arrives as a Function parameter) and any other host
    // class the generated code was handed.
    let callee = eval_expr(ctx, &n.callee, env_idx);
    let callee_idx = root_push(callee);
    let codegen_blocked =
        !ctx.strings_allowed && is_string_codegen_callee(ctx, root_get(callee_idx));
    let wasm_codegen_blocked =
        !ctx.wasm_allowed && is_wasm_module_constructor(ctx, root_get(callee_idx));
    let by_name = calls_by_name(ctx, &n.callee, env_idx);
    let args = eval_args(ctx, args_ast, env_idx);
    if codegen_blocked {
        bridge::throw_eval_error("Code generation from strings disallowed for this context");
    }
    if wasm_codegen_blocked {
        bridge::throw_wasm_codegen_error("WebAssembly.Module");
    }
    mark_by_name(by_name, root_get(callee_idx), &args);
    let result = bridge::construct(root_get(callee_idx), &args);
    let result_idx = root_push(result);
    let result = [
        "Object",
        "Array",
        "Error",
        "TypeError",
        "RangeError",
        "SyntaxError",
        "ReferenceError",
        "Promise",
    ]
    .into_iter()
    .find(|name| {
        bridge::get_member(root_get(ctx.intrinsics_idx), name).to_bits()
            == root_get(callee_idx).to_bits()
    })
    .map(|name| {
        bridge::attach_intrinsic_prototype(root_get(result_idx), root_get(ctx.intrinsics_idx), name)
    })
    .unwrap_or_else(|| root_get(result_idx));
    roots_truncate(callee_idx);
    result
}
