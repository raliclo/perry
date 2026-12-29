//! EXPERIMENT (`PERRY_DOE=instplain`, `instarray`): a plain object or a plain
//! array against a builtin constructor is answered from two headers.
//!
//! `v instanceof C` asks GetMethod(C, @@hasInstance), then looks for
//! `C.prototype` on the chain of `v`. For a builtin `C`, `C.prototype` is
//! neither writable nor configurable, and the method is
//! `%Function.prototype%[@@hasInstance]`, which is neither either. Only two
//! acts of the program can change the method: an own `@@hasInstance` on a
//! builtin constructor, or another [[Prototype]] of one. Both arm
//! [`HOOK_LATCH`], which never goes back.
//!
//! The chain of a plain object ends in `%Object.prototype%` or null, and that
//! of a plain array in `%Array.prototype%` and `%Object.prototype%`: the
//! prototype of no constructor admitted here.

use super::*;
use crate::object::global_this_tables::{
    BuiltinConstructorIdentity as Identity, BuiltinInstanceIdentity,
    GLOBAL_THIS_BUILTIN_CONSTRUCTORS,
};
use crate::registry_latch::RegistryLatch;

/// Armed once `@@hasInstance` of some builtin constructor may be a function of
/// the program. Process-wide, so every worker sees it.
static HOOK_LATCH: RegistryLatch = RegistryLatch::new();

/// The constructors whose instances have a prototype of their own, by identity.
/// `Object` is the one whose prototype every plain chain holds. `Function` and
/// `SyntaxError` (declared with a writable `prototype`) keep the general path.
const ADMITTED: u128 = {
    let (mut mask, mut i) = (0u128, 0);
    while i < GLOBAL_THIS_BUILTIN_CONSTRUCTORS.len() {
        let row = &GLOBAL_THIS_BUILTIN_CONSTRUCTORS[i];
        if matches!(
            row.instance_identity,
            Some(BuiltinInstanceIdentity::Class(_))
        ) && !matches!(
            row.identity,
            Identity::Object | Identity::Function | Identity::SyntaxError
        ) {
            mask |= 1 << (row.identity as u32);
        }
        i += 1;
    }
    mask
};

/// The builtin constructor identity in a closure header, 0 for none.
#[inline(always)]
unsafe fn identity_bits(closure: usize) -> u32 {
    let word = (*(closure as *const crate::closure::ClosureHeader)).capture_count;
    (word & crate::codegen_abi::CLOSURE_CONSTRUCT_MASK)
        >> crate::codegen_abi::CLOSURE_CONSTRUCT_SHIFT
}

/// Whether the switched fronts prove that `value` is no instance of `type_ref`.
/// `false` decides nothing.
#[inline(always)]
pub(super) unsafe fn is_no_instance(value: f64, type_ref: f64) -> bool {
    use crate::doe;
    use crate::value::addr_class::pointer_value_header;
    let (plain, array) = (doe::on(doe::INST_PLAIN), doe::on(doe::INST_ARRAY));
    if !(plain | array) {
        return false;
    }
    let (Some(left), Some(right)) = (
        pointer_value_header(value.to_bits()),
        pointer_value_header(type_ref.to_bits()),
    ) else {
        return false;
    };
    if right.obj_type != crate::gc::GC_TYPE_CLOSURE
        || right.gc_flags & crate::gc::GC_FLAG_FORWARDED != 0
    {
        return false;
    }
    let identity = identity_bits(value_addr(type_ref));
    if ADMITTED >> identity & 1 == 0 || HOOK_LATCH.is_armed() {
        return false;
    }
    if plain && crate::gc_type_is_object!(left.obj_type) {
        return left.gc_flags & crate::gc::GC_FLAG_FORWARDED == 0
            && terminal_prototype_id(value).is_some();
    }
    // `Array.prototype` is an array too: once any array has a [[Prototype]] of
    // its own, the chain of a plain one is no longer known here.
    array
        && left.obj_type == crate::gc::GC_TYPE_ARRAY
        && identity != Identity::Array as u32
        && left.gc_flags & crate::gc::GC_FLAG_FORWARDED == 0
        && left._reserved & crate::gc::GC_ARRAY_CUSTOM_PROTO == 0
        && !crate::object::prototype_chain::array_static_proto_recorded()
}

/// Function `closure` gets the [[Prototype]] `proto_bits`. Another builtin
/// constructor or `%Function.prototype%` leaves the hook of a builtin
/// constructor as it is, since a hook on either arms the latch by itself.
pub(crate) unsafe fn note_constructor_relinked(closure: usize, proto_bits: u64) {
    if identity_bits(closure) == 0 || HOOK_LATCH.is_armed() {
        return;
    }
    let proto = value_addr(f64::from_bits(proto_bits));
    let keeps = crate::value::addr_class::pointer_value_header(proto_bits).is_some()
        && (proto == crate::array::intrinsic_prototype_addr_if_bound(Identity::Function)
            || crate::closure::is_closure_ptr(proto) && identity_bits(proto) != 0);
    if !keeps {
        HOOK_LATCH.arm();
    }
}

/// Function `closure` gets the own symbol key `symbol`.
pub(crate) unsafe fn note_constructor_symbol(closure: usize, symbol: usize) {
    if identity_bits(closure) != 0
        && !HOOK_LATCH.is_armed()
        && symbol == crate::symbol::well_known_symbol("hasInstance") as usize
    {
        HOOK_LATCH.arm();
    }
}
