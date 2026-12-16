//! Object-literal lowering (extracted from `expr.rs`, issue #1098).
//!
//! # Layer 1 migrated module (#7615, slice 3)
//!
//! Nothing here names `expr::temp_root`. The half-built object is rooted
//! through [`crate::rooting::with_rooted_accumulator`] while the property
//! values are lowered. `crate::rooting::migration_ledger` fails the build if
//! this module reaches back into the raw API.
//!
//! A property value is stored exactly as lowered. A method's `this` is the
//! receiver of each activation (`codegen/closure.rs` binds it at entry), and a
//! closure that captures `this` captured it lexically, so the built object is
//! never written into a closure (#12209).

use anyhow::Result;
use perry_hir::Expr;

use super::{lower_expr, nanbox_pointer_inline, FnCtx};
use crate::rooting::{self, Arg, Repr};
use crate::types::{I32, I64, PTR};

/// Lower an object literal `{ k1: v1, k2: v2, … }`.
///
/// Pattern:
/// ```llvm
/// %obj = call i64 @js_object_alloc_with_shape(i32 SHAPE, i32 N, ptr @keys, i32 LEN)
/// ; for each (index, value), in source order:
/// %v = <lower value expression>                       ; double
/// call void @js_object_set_field(i64 %obj, i32 IDX, i64 <bits of %v>)
/// ; the result is %obj NaN-boxed with POINTER_TAG
/// ```
///
/// The packed key list is interned via the StringPool, so literals with the
/// same keys in the same order share one global string and one shape.
/// `class_id=0` is the anonymous-object class. The runtime allocates at
/// least 8 inline field slots regardless of `field_count` to prevent
/// buffer overflow on later set_field calls
/// (see `crates/perry-runtime/src/object.rs:500`).
pub(crate) fn lower_object_literal(
    ctx: &mut FnCtx<'_>,
    props: &[(String, Expr)],
) -> Result<String> {
    // A complete ConstFn literal has one seeded final birth. Other literals
    // retain their own construction semantics and ordinary representation.
    if let Some(born) =
        crate::codegen::static_constfn::birth_literal(ctx, props, 0, props.len() as u32, 0)
    {
        return born;
    }
    // #6951: the object handle is allocated BEFORE the property values are
    // lowered and lives in an SSA register across all of them. `{ a: s, b: f() }`
    // therefore had its half-built object swept by `f`'s collection, and the
    // remaining field stores landed in recycled memory. Root the handle when any
    // initializer can collect; literals of plain locals emit no extra IR.
    let protect_handle = rooting::any_operand_may_collect(ctx, props.iter().map(|(_, v)| v));
    let field_count = props.len() as u32;
    let n_str = field_count.to_string();

    // Source-ordered accessor/computed builders start with this empty literal.
    // The legacy shape-cache allocator is classless but unmarked; the existing
    // plain-record funnel records ordinary [[Set]] before the first stamp.
    if props.is_empty() {
        let object = ctx
            .block()
            .call(I64, "js_object_alloc_plain", &[(I32, "0")]);
        return Ok(nanbox_pointer_inline(ctx.block(), &object));
    }

    // Keys are written by INDEX into a shape-cache allocation, which skips
    // the per-field linear key search of `js_object_set_field_by_name`.
    // Build packed keys "k1\0k2\0…" interned in the StringPool (shared
    // across all literals with the same key set + order).
    let mut packed_keys = String::new();
    for (k, _) in props {
        packed_keys.push_str(k);
        packed_keys.push('\0');
    }
    let keys_idx = ctx.strings.intern(&packed_keys);
    let keys_entry = ctx.strings.entry(keys_idx);
    let keys_global = format!("@{}", keys_entry.bytes_global);
    let keys_len_str = keys_entry.byte_len.to_string();

    // Stable shape_id derived from the packed-keys bytes. SHAPE_INLINE_CACHE
    // is a 256-slot direct-mapped array; collisions fall through to the
    // overflow HashMap, so any deterministic non-zero u32 works. FNV-1a
    // is fast, dependency-free, and well-distributed across small inputs.
    let mut shape_id: u32 = 0x811c9dc5;
    for b in packed_keys.as_bytes() {
        shape_id ^= *b as u32;
        shape_id = shape_id.wrapping_mul(0x01000193);
    }
    if shape_id == 0 {
        // shape_cache_get treats shape_id == 0 as "empty slot"; bump to 1.
        shape_id = 1;
    }
    let shape_id_str = shape_id.to_string();

    let obj_handle = ctx.block().call(
        I64,
        "js_object_alloc_with_shape",
        &[
            (I32, &shape_id_str),
            (I32, &n_str),
            (PTR, &keys_global),
            (I32, &keys_len_str),
        ],
    );

    rooting::with_rooted_accumulator(
        ctx,
        Repr::Ptr,
        &obj_handle,
        protect_handle,
        |ctx, obj| {
            for (i, (_, value_expr)) in props.iter().enumerate() {
                let v = lower_expr(ctx, value_expr)?;
                let idx_str = i.to_string();
                // Issue #448: the runtime `js_object_set_field` takes its
                // value as `JSValue` (`#[repr(transparent)] u64`), which the
                // System V / AArch64 / Win64 ABIs all pass in a *general*-
                // purpose register. The lowered NaN-box `v` is a `double`,
                // which the same ABIs pass in a *floating-point* register.
                // Without the bitcast the call sent the value in xmm0 / d0
                // while Rust read garbage from rdx / x2, so generator iter
                // objects (`{next, return, throw}` literals built via the
                // shape-cache fast path) read back closure-typed fields as
                // `0` — and the resulting `__iter.next()` dispatch never
                // returned a real iter-result, so `for…of` over a class
                // implementing `*[Symbol.iterator]()` hung forever
                // allocating empty results.
                let v_bits = ctx.block().bitcast_double_to_i64(&v);
                obj.call_void(
                    ctx,
                    "js_object_set_field",
                    &[Arg::Plain(I32, &idx_str), Arg::Plain(I64, &v_bits)],
                );
            }
            Ok(())
        },
        |ctx, obj_handle| Ok(nanbox_pointer_inline(ctx.block(), obj_handle)),
    )
}

#[cfg(test)]
mod tests {
    use perry_hir::types::Type;
    use perry_hir::{Expr, Function, Module as HirModule, Param, Stmt};

    /// A `captures_this` closure: an arrow, or (`is_arrow: false`) the shape a
    /// generator / async resumption takes. `captures` makes the reserved `this`
    /// slot index differ between the two values of the fixture.
    fn this_closure(func_id: u32, captures: Vec<u32>, is_arrow: bool) -> Expr {
        let param_id = 10 + func_id;
        let mut body = vec![Stmt::Return(Some(Expr::This), 0)];
        if let Some(&c) = captures.first() {
            body.insert(0, Stmt::Expr(Expr::LocalGet(c)));
        }
        Expr::Closure {
            type_params: Vec::new(),
            byte_offset: 0,
            func_id,
            params: vec![Param {
                byte_offset: 0,
                id: param_id,
                name: "k".to_string(),
                ty: Type::Any,
                default: None,
                decorators: Vec::new(),
                is_rest: false,
                arguments_object: None,
            }],
            return_type: Type::Any,
            body,
            captures,
            mutable_captures: Vec::new(),
            captures_this: true,
            captures_new_target: false,
            construct_only: false,
            enclosing_class: None,
            is_arrow,
            is_async: false,
            is_generator: false,
            is_strict: true,
        }
    }

    /// `build`'s body for `{ next: <resumption>, tag: {}, arrow: <arrow>, last: {} }`.
    fn build_ir() -> String {
        let mut hir = HirModule::new("objlit_this_slot_test");
        hir.functions.push(Function {
            byte_offset: 0,
            id: 0,
            name: "build".to_string(),
            type_params: Vec::new(),
            params: Vec::new(),
            return_type: Type::Any,
            body: vec![
                Stmt::Let {
                    lexical: false,
                    byte_offset: 0,
                    id: 5,
                    name: "base".to_string(),
                    ty: Type::Number,
                    mutable: false,
                    init: Some(Expr::Number(1.0)),
                },
                Stmt::Return(
                    Some(Expr::Object(vec![
                        ("next".to_string(), this_closure(1, Vec::new(), false)),
                        ("tag".to_string(), Expr::Object(Vec::new())),
                        ("arrow".to_string(), this_closure(2, vec![5], true)),
                        ("last".to_string(), Expr::Object(Vec::new())),
                    ])),
                    0,
                ),
            ],
            is_async: false,
            is_generator: false,
            is_strict: true,
            is_exported: false,
            captures: Vec::new(),
            decorators: Vec::new(),
            was_plain_async: false,
            was_unrolled: false,
            construct_only: false,
        });
        let opts = crate::CompileOptions {
            emit_ir_only: true,
            ..Default::default()
        };
        let ir = String::from_utf8(crate::compile_module(&hir, opts).expect("compiles"))
            .expect("LLVM IR is UTF-8");
        let marker = if ir.contains("__build$this(") {
            "__build$this("
        } else {
            "__build("
        };
        let mut body = Vec::new();
        let mut inside = false;
        for line in ir.lines() {
            if line.starts_with("define ") {
                inside = line.contains(marker);
                continue;
            }
            if inside {
                if line == "}" {
                    break;
                }
                body.push(line.trim());
            }
        }
        assert!(!body.is_empty(), "no `build` body in the emitted IR:\n{ir}");
        body.join("\n")
    }

    /// #12209: a closure that captures `this` holds its creator's lexical
    /// receiver. The literal stores it as lowered and never writes the built
    /// object into its reserved `this` slot afterwards.
    #[test]
    fn a_this_capturing_value_is_stored_without_patching_its_this_slot() {
        let ir = build_ir();
        assert!(
            ir.contains("@js_object_alloc_with_shape("),
            "the literal allocates through the shape cache:\n{ir}"
        );
        assert_eq!(
            ir.matches("@js_object_set_field(").count(),
            4,
            "every property is stored by index:\n{ir}"
        );
        assert!(
            !ir.contains("@js_object_set_field_by_name("),
            "no by-name store remains:\n{ir}"
        );
        let last_store = ir.rfind("@js_object_set_field(").expect("an indexed store");
        let tail = &ir[last_store..];
        assert!(
            !tail.contains("@js_closure_set_capture_bits(")
                && !tail.contains("@js_object_get_field("),
            "nothing re-reads a stored closure to rewrite its `this` slot:\n{tail}"
        );
    }
}
