//! `super(...)` as a call to the parent's standalone constructor symbol, so
//! the parent keeps its own frame in `err.stack` (#17255).
//!
//! An inlined parent body has no physical frame. The codebase's policy for
//! the same trade-off on LLVM inlining (`codegen/closed_targets.rs`) keeps a
//! body that may record frames a call. The LLVM-level fact
//! (`gc_call_effects::frame_silent_functions`) needs every function lowered,
//! which the parent is not when this decision is made, so
//! [`parent_body_frame_silent`] is its source-level under-approximation: a
//! body it calls silent stores only literals and locals into `this`.
//!
//! Only the standalone `<class>_constructor` of the class itself takes the
//! call. A `new` site that inlines the constructor, and scalar replacement,
//! need the parent's stores in the same frame, so they keep the inline.

#[cfg(test)]
#[path = "super_frame_tests.rs"]
mod tests;

use super::FnCtx;
use perry_hir::{Class, Expr, Stmt};

fn is_derived(class: &Class) -> bool {
    class.extends.is_some()
        || class.extends_name.is_some()
        || class.native_extends.is_some()
        || class.extends_expr.is_some()
}

/// The parent `super(...)` reaches through constructor-free locals, as the
/// inline arm walks it, when that parent has a local body.
fn effective_parent<'a>(ctx: &FnCtx<'a>, class: &Class) -> Option<(String, &'a Class)> {
    let mut name = class.extends_name.clone()?;
    let mut parent = ctx.classes.get(name.as_str()).copied()?;
    for _ in 0..64 {
        if parent.constructor.is_some() {
            return Some((name, parent));
        }
        if ctx
            .imported_class_ctors
            .get(&name)
            .is_some_and(|ctor| ctor.stops_constructor_walk())
        {
            return None;
        }
        name = parent.extends_name.clone()?;
        parent = ctx.classes.get(name.as_str()).copied()?;
    }
    None
}

/// No class above `class` runs code or initializes a field.
fn empty_chain(ctx: &FnCtx<'_>, class: &Class) -> bool {
    let mut owner = class;
    for _ in 0..64 {
        if owner.native_extends.is_some() || owner.extends_expr.is_some() {
            return false;
        }
        let Some(name) = owner.extends_name.as_deref() else {
            return owner.extends.is_none();
        };
        let Some(parent) = ctx.classes.get(name).copied() else {
            return false;
        };
        if parent.constructor.is_some() || !parent.fields.is_empty() {
            return false;
        }
        owner = parent;
    }
    false
}

fn silent_value(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Undefined
            | Expr::Null
            | Expr::Bool(_)
            | Expr::Number(_)
            | Expr::Integer(_)
            | Expr::LocalGet(_)
    )
}

/// The parent body cannot create an `Error`: it stores only literals and
/// locals into `this`, and its own `super()` reaches no code. Source
/// `this.x = v` is a `PutValueSet`; `PropertySet` is the synthesized spelling.
pub(crate) fn parent_body_frame_silent(ctx: &FnCtx<'_>, parent: &Class, body: &[Stmt]) -> bool {
    body.iter().all(|stmt| match stmt {
        Stmt::Expr(Expr::PropertySet { object, value, .. }) => {
            matches!(**object, Expr::This) && silent_value(value)
        }
        Stmt::Expr(Expr::PutValueSet {
            target,
            key,
            value,
            receiver,
            ..
        }) => {
            matches!(**target, Expr::This)
                && matches!(**receiver, Expr::This)
                && matches!(**key, Expr::String(_))
                && silent_value(value)
        }
        Stmt::Expr(Expr::SuperCall(args, _)) => args.is_empty() && empty_chain(ctx, parent),
        _ => false,
    })
}

/// The parent whose standalone constructor `super(...)` in `class`'s own
/// standalone constructor calls, or `None` when the parent body is inlined.
/// The constructor prologue asks the same question before staging the
/// ancestors' fields: the called symbol stages them itself.
pub(crate) fn called_parent<'a>(
    ctx: &FnCtx<'a>,
    class: &Class,
    ctor_body: &[Stmt],
) -> Option<(String, &'a Class)> {
    let standalone = ctx
        .ctor_receiver
        .as_ref()
        .is_some_and(|(_, owner)| *owner == class.name)
        && ctx.class_stack.len() == 1
        && ctx.scalar_ctor_target.is_empty();
    if !standalone || class.constructor.is_none() || !is_derived(class) {
        return None;
    }
    // A `super()` inside an arrow lowers in the arrow's function, which
    // inlines; the prologue must then stage the ancestors as before.
    if crate::collectors::body_contains_closure(ctor_body) {
        return None;
    }
    if crate::expr::super_constructor::requires_live(ctx, class)
        || crate::lower_call::native_instance_base_in_chain(ctx, class).is_some()
    {
        return None;
    }
    let (name, parent) = effective_parent(ctx, class)?;
    let body = &parent.constructor.as_ref()?.body;
    if parent_body_frame_silent(ctx, parent, body)
        || !crate::lower_call::local_constructor_symbol_exists(ctx, parent)
    {
        return None;
    }
    Some((name, parent))
}
