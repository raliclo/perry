//! `util.inspect` runs a `[util.inspect.custom]` hook with `this` = the value
//! shown, whether the hook is its own or inherited from a prototype (#17151).
use std::cell::Cell;

thread_local! {
    static SEEN_THIS: Cell<u64> = const { Cell::new(0) };
}

extern "C" fn recording_hook(
    _closure: *const crate::closure::ClosureHeader,
    this: crate::closure::JsThis,
    _depth: f64,
    _options: f64,
    _inspect: f64,
) -> f64 {
    SEEN_THIS.with(|seen| seen.set(this.as_f64().to_bits()));
    crate::value::js_nanbox_string(crate::string::js_string_from_bytes(b"H".as_ptr(), 1) as i64)
}

/// `util.inspect(value)` and the receiver its hook saw.
unsafe fn inspect_with_receiver(value: f64) -> (String, u64) {
    SEEN_THIS.with(|seen| seen.set(0));
    (super::format_jsvalue(value, 0), SEEN_THIS.with(Cell::get))
}

#[test]
fn own_and_prototype_hooks_run_with_the_value_as_this() {
    let _global = crate::gc::global_side_table_test_lock();
    unsafe {
        let key = b"nodejs.util.inspect.custom";
        let sym = crate::symbol::js_symbol_for(crate::value::js_nanbox_string(
            crate::string::js_string_from_bytes(key.as_ptr(), key.len() as u32) as i64,
        ));
        let hook = crate::value::js_nanbox_pointer(crate::closure::js_closure_alloc(
            crate::fn_info!(recording_hook, 3; with_declared(3)),
            0,
        ) as i64);
        let new_object =
            || crate::value::js_nanbox_pointer(crate::object::js_object_alloc(0, 0) as i64);

        let own = new_object();
        crate::symbol::js_object_set_symbol_property(own, sym, hook);
        assert_eq!(inspect_with_receiver(own), ("H".to_string(), own.to_bits()));

        let proto = new_object();
        crate::symbol::js_object_set_symbol_property(proto, sym, hook);
        let instance = crate::object::js_object_create(proto);
        assert_eq!(
            inspect_with_receiver(instance),
            ("H".to_string(), instance.to_bits())
        );
    }
}
