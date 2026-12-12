//! `RuntimeImports`: the JS-bridge runtime functions imported by the generated
//! WASM module.

/// Function indices of the `rt.*` WASM imports, assigned in import order.
#[derive(Clone, Copy)]
pub(super) struct RuntimeImports {
    pub(super) string_new: u32,
    pub(super) try_end: u32,
    /// Declared for the ABI only: Wasm reads the exported `__perry_has_exc` global.
    #[allow(dead_code)]
    pub(super) has_exception: u32,
    pub(super) mem_call: u32,
    pub(super) mem_call_i32: u32,
    // Pure-i32 helpers for inline NaN-box predicates (no memory frame, never throw)
    pub(super) str_nonempty: u32,
    pub(super) handle_is_truthy: u32,
    pub(super) str_eq_id: u32,
    pub(super) handle_strict_eq: u32,
    pub(super) method_get_ref: u32, // (base_addr) -> externref transient { r, m, f }
    pub(super) method_invoke_ref: u32, // (ref, arg_count, base_addr, is_spread) -> i64 NaN-boxed result
}
