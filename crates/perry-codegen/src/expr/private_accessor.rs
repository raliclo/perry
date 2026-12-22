//! An instance private accessor (`recv.#x`, `recv.#x = v` with `get #x` /
//! `set #x`) of a class born on its static family layout (#11791).
//!
//! A receiver on one of the family's layout words that holds the class brand
//! (`private_family`) has the accessor, and nothing can replace it, so its
//! compiled body is called directly. Every other receiver takes the runtime's
//! guard, which throws or records the hint the by-name access consumes.

use anyhow::Result;
use perry_hir::Expr;

use super::{emit_string_literal_global, lower_expr, FnCtx};
use crate::types::{DOUBLE, I32, I64, PTR};

/// `Expr::PrivateGuard` wire codes (`perry_hir::PrivKind`).
const KIND_GET: u8 = 2;
const KIND_SET: u8 = 3;
const KIND_GET_SET: u8 = 4;

pub(crate) struct PrivateAccessor<'e> {
    receiver: &'e Expr,
    class_id: u32,
    name: &'e str,
    kind: u8,
    receiver_is_brand_owner: bool,
    body: String,
    family: super::private_family::FamilyElement,
}

/// `object` as the guard of a private accessor's read (or `set`), when the
/// class is a family of this module and its body can be called directly.
pub(crate) fn site<'e>(
    ctx: &FnCtx<'_>,
    object: &'e Expr,
    set: bool,
) -> Option<PrivateAccessor<'e>> {
    let Expr::PrivateGuard {
        class_name,
        class_id,
        field_name,
        kind,
        op,
        receiver_is_brand_owner,
        object: receiver,
    } = object
    else {
        return None;
    };
    let half = if set { KIND_SET } else { KIND_GET };
    if (*kind != half && *kind != KIND_GET_SET)
        || *op != u8::from(set)
        || *class_id == 0
        || ctx.class_ids.get(class_name) != Some(class_id)
        || !ctx.scalar_ctor_target.is_empty()
    {
        return None;
    }
    let member = format!("{}{field_name}", if set { "__set_" } else { "__get_" });
    let body = ctx.methods.get(&(class_name.clone(), member))?;
    let prefix = ctx.strings.module_prefix();
    if prefix.is_empty() || !body.starts_with(&format!("perry_method_{prefix}__")) {
        return None;
    }
    let brand = perry_hir::private_names::private_brand_key(*class_id);
    Some(PrivateAccessor {
        receiver,
        class_id: *class_id,
        name: field_name,
        kind: *kind,
        receiver_is_brand_owner: *receiver_is_brand_owner,
        body: body.clone(),
        family: super::private_family::element(ctx, *class_id, &brand)?
            .on_receiver(ctx, receiver, &brand),
    })
}

/// Call the accessor's body on `obj` when it is an instance on the family
/// layout, else run the runtime's guard and then `by_name` on the object the
/// guard returns. `value`: the setter's argument.
fn emit(
    ctx: &mut FnCtx<'_>,
    site: &PrivateAccessor<'_>,
    obj: &str,
    value: Option<&str>,
    by_name: impl FnOnce(&mut FnCtx<'_>, &str) -> String,
) -> String {
    let direct_idx = ctx.new_block("paccessor.direct");
    let slow_idx = ctx.new_cold_block("paccessor.runtime");
    let join_idx = ctx.new_block("paccessor.join");
    let direct_l = ctx.block_label(direct_idx);
    let slow_l = ctx.block_label(slow_idx);
    let join_l = ctx.block_label(join_idx);
    super::private_family::emit_branch(ctx, &site.family, obj, &direct_l, &slow_l);

    ctx.current_block = direct_idx;
    let args: Vec<_> = std::iter::once((DOUBLE, obj))
        .chain(value.map(|v| (DOUBLE, v)))
        .collect();
    let direct = ctx.block().call(DOUBLE, &site.body, &args);
    let direct_end = ctx.block_label(ctx.current_block);
    ctx.block().br(&join_l);

    ctx.current_block = slow_idx;
    let owner = if site.receiver_is_brand_owner {
        obj.to_string()
    } else {
        super::this_super_call::load_private_brand_owner(ctx)
    };
    let name = emit_string_literal_global(ctx, site.name);
    let guarded = ctx.block().call(
        DOUBLE,
        "js_private_guard",
        &[
            (DOUBLE, obj),
            (DOUBLE, &owner),
            (I32, &site.class_id.to_string()),
            (PTR, &name),
            (I32, &site.name.len().to_string()),
            (I32, &site.kind.to_string()),
            (I32, if value.is_some() { "1" } else { "0" }),
        ],
    );
    let slow = by_name(ctx, &guarded);
    let slow_end = ctx.block_label(ctx.current_block);
    ctx.block().br(&join_l);

    ctx.current_block = join_idx;
    ctx.block()
        .phi(DOUBLE, &[(&direct, &direct_end), (&slow, &slow_end)])
}

fn key_box(ctx: &mut FnCtx<'_>, property: &str) -> String {
    let key = ctx.strings.intern(property);
    let global = format!("@{}", ctx.strings.entry(key).handle_global);
    ctx.block().load(DOUBLE, &global)
}

/// `recv.#x`.
pub(crate) fn lower_get(
    ctx: &mut FnCtx<'_>,
    site: PrivateAccessor<'_>,
    property: &str,
) -> Result<String> {
    let obj = lower_expr(ctx, site.receiver)?;
    Ok(emit(ctx, &site, &obj, None, |ctx, guarded| {
        let key = key_box(ctx, property);
        let blk = ctx.block();
        let bits = blk.bitcast_double_to_i64(guarded);
        let key = blk.bitcast_double_to_i64(&key);
        let key = blk.and(I64, &key, crate::nanbox::POINTER_MASK_I64);
        blk.call(
            DOUBLE,
            "js_object_get_field_by_name_f64",
            &[(I64, &bits), (I64, &key)],
        )
    }))
}

/// `recv.#x = value`; the assigned value. The brand is checked after the
/// value is evaluated (PrivateSet runs at PutValue).
pub(crate) fn lower_set(
    ctx: &mut FnCtx<'_>,
    site: PrivateAccessor<'_>,
    property: &str,
    value: &Expr,
) -> Result<String> {
    let (vals, mut group) =
        crate::lower_call::lower_operand_list_rooted(ctx, &[site.receiver, value])?;
    let result = group.adopt_emitted(ctx, crate::rooting::Repr::Boxed, &vals[1], true);
    emit(ctx, &site, &vals[0], Some(&vals[1]), |ctx, guarded| {
        let key = key_box(ctx, property);
        ctx.block().call(
            DOUBLE,
            "js_put_value_set",
            &[
                (DOUBLE, guarded),
                (DOUBLE, &key),
                (DOUBLE, &vals[1]),
                (DOUBLE, guarded),
                (I32, "1"),
            ],
        )
    });
    let value = group.reread_emitted(ctx, result);
    group.release(ctx);
    Ok(value)
}

/// `#x in obj` for an element of a class family: true straight away on a
/// receiver at the family's layout that holds it, else `check`.
pub(crate) fn emit_brand_check(
    ctx: &mut FnCtx<'_>,
    element: &super::private_family::FamilyElement,
    obj: &str,
    check: impl FnOnce(&mut FnCtx<'_>) -> String,
) -> String {
    let hit_idx = ctx.new_block("pin.hit");
    let slow_idx = ctx.new_cold_block("pin.runtime");
    let join_idx = ctx.new_block("pin.join");
    let hit_l = ctx.block_label(hit_idx);
    let slow_l = ctx.block_label(slow_idx);
    let join_l = ctx.block_label(join_idx);
    super::private_family::emit_branch(ctx, element, obj, &hit_l, &slow_l);
    ctx.current_block = hit_idx;
    ctx.block().br(&join_l);
    ctx.current_block = slow_idx;
    let slow = check(ctx);
    let slow_end = ctx.block_label(ctx.current_block);
    ctx.block().br(&join_l);
    ctx.current_block = join_idx;
    let yes = crate::nanbox::double_literal(f64::from_bits(crate::nanbox::TAG_TRUE));
    ctx.block()
        .phi(DOUBLE, &[(&yes, &hit_l), (&slow, &slow_end)])
}
