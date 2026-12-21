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
    /// Index of the first `NUM_IMPORTS` entry; the rest follow in order. None when the
    /// program has no `%`, `**` or `Math.*` (`WasmModuleEmitter::uses_num_imports`).
    pub(super) num_base: Option<u32>,
    /// `(op, base_addr) -> exception flag`: Map get/set/has/delete in one bridge. None when
    /// the program has no such call (`WasmModuleEmitter::uses_map_call`); the calls then
    /// take their own bridges.
    pub(super) map_call: Option<u32>,
}

/// Number operations imported with f64 parameters and result, in import order. They take
/// plain numbers only, so no NaN-boxed payload crosses and the runtime passes them to wasm
/// unwrapped: V8 calls a `Math` builtin imported this way without entering JS.
pub(super) const NUM_IMPORTS: &[(&str, usize)] = &[
    ("num_mod", 2),
    ("num_pow", 2),
    ("num_atan2", 2),
    ("num_hypot", 2),
    ("num_imul", 2),
    ("num_log", 1),
    ("num_log2", 1),
    ("num_log10", 1),
    ("num_log1p", 1),
    ("num_exp", 1),
    ("num_expm1", 1),
    ("num_sin", 1),
    ("num_cos", 1),
    ("num_tan", 1),
    ("num_asin", 1),
    ("num_acos", 1),
    ("num_atan", 1),
    ("num_sinh", 1),
    ("num_cosh", 1),
    ("num_tanh", 1),
    ("num_asinh", 1),
    ("num_acosh", 1),
    ("num_atanh", 1),
    ("num_cbrt", 1),
    ("num_clz32", 1),
];

impl RuntimeImports {
    /// The function index of `NUM_IMPORTS` entry `name`, or None when the module imports
    /// none of them: the caller then takes the operation's bridge.
    pub(super) fn num(&self, name: &str) -> Option<u32> {
        let pos = NUM_IMPORTS
            .iter()
            .position(|(n, _)| *n == name)
            .unwrap_or_else(|| panic!("{name} is not in NUM_IMPORTS"));
        Some(self.num_base? + pos as u32)
    }
}
