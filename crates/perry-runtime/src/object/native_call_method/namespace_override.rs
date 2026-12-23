//! #10848: a user replacement of a native namespace method (`console.error =
//! f`, `console[m] = f`) called through the dynamic dispatcher.
//!
//! Every READ of `console.error` already returns the replacement; the call must honour it too.

/// `(module, method)` pairs whose user override is executing on this
/// thread. A JS throw crossing the override skips the pop below; the
/// catching landing pad pops the entry by its frame mark
/// (`crate::exception::marks`).
///
/// A field of the per-thread record of frame-marked stacks
/// ([`crate::exception::marks::CatchStacks`]).
static RUNNING: crate::exception::marks::CatchStackKey<(String, String)> =
    crate::exception::marks::CatchStackKey::new(|stacks| &stacks.namespace_override);

pub(crate) fn namespace_override_unwind_to(sp: usize) {
    RUNNING.with(|r| {
        r.borrow_mut().unwind_to(sp);
    });
}

#[cfg(any(test, target_os = "wasi"))]
pub(crate) fn namespace_override_restore_depth(depth: usize) {
    RUNNING.with(|r| {
        r.borrow_mut().restore_depth(depth);
    });
}

pub(crate) fn namespace_override_check_marks(sp: usize) {
    RUNNING.with(|r| {
        crate::exception::marks::check_marks(r.borrow().marks(), sp, "namespace_override")
    });
}

#[cfg(test)]
pub(crate) fn namespace_override_depth() -> usize {
    RUNNING.with(|r| r.borrow().len())
}

#[cfg(test)]
pub(crate) fn test_push_catch_namespace_override(marker: u32, mark: usize) {
    RUNNING.with(|r| {
        r.borrow_mut()
            .push(mark, ("catch-savepoint".to_string(), marker.to_string()))
    });
}

/// Invoke a user replacement of `module.method_name` with the namespace as
/// `this`. `None` when the method was not replaced (or holds a non-callable),
/// so the caller dispatches to the native implementation.
///
/// The original builtin value — a bound-native closure that re-enters the
/// dispatcher for the same `(module, method)` — is a common replacement: the
/// restore half of a capture (`const orig = console.log; …; console.log =
/// orig`), or a wrapper that forwards to it (`console.log = orig.bind(console)`).
/// While an override for a pair is running, a nested dispatch of the same pair
/// therefore goes native instead of finding the override again and recursing
/// until the depth guard returns a stub (which printed nothing).
pub(super) unsafe fn call_native_namespace_override(
    root_scope: &crate::gc::RuntimeHandleScope,
    namespace: f64,
    module: String,
    method_name: &str,
    args: &[f64],
) -> Option<f64> {
    let running = RUNNING.with(|r| {
        r.borrow()
            .iter()
            .any(|(m, n)| *m == module && n == method_name)
    });
    if running {
        return None;
    }
    let namespace_handle = root_scope.root_nanbox_f64(namespace);
    let args_handles = root_scope.root_nanbox_f64_slice(args);
    // Allocates (the probe key string): everything live is rooted above.
    let own = crate::object::native_module::native_namespace_user_value(&module, method_name)?;
    // A primitive (a deleted member reads `undefined`) is not callable.
    if !crate::value::JSValue::from_bits(own.to_bits()).is_pointer() {
        crate::closure::throw_not_callable();
    }
    if !crate::closure::is_closure_ptr(crate::value::js_nanbox_get_pointer(own) as usize) {
        return None;
    }
    let method_handle = root_scope.root_nanbox_f64(own);
    let bound = crate::closure::clone_closure_rebind_this(
        method_handle.get_nanbox_f64().to_bits(),
        namespace_handle.get_nanbox_f64(),
    );
    let bound_handle = root_scope.root_nanbox_f64(f64::from_bits(bound));

    struct Running;
    impl Drop for Running {
        fn drop(&mut self) {
            RUNNING.with(|r| {
                r.borrow_mut().pop();
            });
        }
    }
    let mark = crate::exception::frame_mark();
    RUNNING.with(|r| r.borrow_mut().push(mark, (module, method_name.to_string())));
    let _running = Running;
    let args = crate::gc::RuntimeHandleScope::refreshed_nanbox_f64_slice(&args_handles);
    Some(crate::closure::native_call_value_this(
        bound_handle.get_nanbox_f64(),
        crate::closure::JsThis::from_f64(namespace_handle.get_nanbox_f64()),
        args.as_ptr(),
        args.len(),
    ))
}

/// The built-in `name` of the native namespace `receiver`, called without
/// asking the namespace for a replacement. `None` when `receiver` is no native
/// namespace, or `name` is a member it inherits.
///
/// # Safety
/// `name_ptr[..name_len]` is readable; `args` are live values.
pub(crate) unsafe fn try_dispatch_namespace_method_value(
    receiver: f64,
    name_ptr: *const i8,
    name_len: usize,
    args: &[f64],
) -> Option<f64> {
    let receiver = crate::value::JSValue::from_bits(receiver.to_bits());
    if !receiver.is_pointer() || name_ptr.is_null() {
        return None;
    }
    let namespace = receiver.as_pointer::<crate::object::ObjectHeader>();
    if !crate::value::addr_class::is_above_handle_band(namespace as usize)
        || !crate::object::is_valid_obj_ptr(namespace.cast())
        || (*namespace).class_id != crate::object::native_module::NATIVE_MODULE_CLASS_ID
    {
        return None;
    }
    let name = std::str::from_utf8(std::slice::from_raw_parts(name_ptr.cast(), name_len)).ok()?;
    if name.starts_with("__perry_")
        || crate::object::native_module::is_namespace_inherited_method(name)
    {
        return None;
    }
    Some(crate::object::dispatch_native_module_method(
        namespace,
        name,
        args.as_ptr(),
        args.len(),
    ))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    thread_local!(static REPLACEMENT_CALLS: Cell<u32> = const { Cell::new(0) });

    extern "C" fn replacement(
        _closure: *const crate::closure::ClosureHeader,
        _this: crate::closure::JsThis,
    ) -> f64 {
        REPLACEMENT_CALLS.with(|calls| calls.set(calls.get() + 1));
        7.0
    }

    #[test]
    fn a_saved_original_never_calls_its_replacement() {
        let _suppressed = crate::gc::GcSuppressScope::new();
        let namespace = crate::object::js_create_native_module_namespace(b"path".as_ptr(), 4);
        let name = b"basename";
        let original = unsafe {
            crate::object::js_native_module_property_by_name(
                b"path".as_ptr(),
                4,
                name.as_ptr(),
                name.len(),
            )
        };
        let closure = crate::closure::js_closure_alloc(crate::fn_info!(replacement, 0), 0);
        crate::object::js_object_set_field_by_name(
            crate::value::js_nanbox_get_pointer(namespace) as *mut crate::object::ObjectHeader,
            crate::string::js_string_from_bytes(name.as_ptr(), name.len() as u32),
            crate::value::js_nanbox_pointer(closure as i64),
        );
        let argument = [crate::value::boxed_text::create_string_f64("/a/b")];
        unsafe {
            crate::closure::native_call_value_this(
                original,
                crate::closure::JsThis::from_f64(namespace),
                argument.as_ptr(),
                1,
            );
        }
        assert_eq!(REPLACEMENT_CALLS.with(Cell::get), 0);
        let called = unsafe {
            crate::object::js_native_call_method(
                namespace,
                name.as_ptr().cast(),
                name.len(),
                argument.as_ptr(),
                1,
            )
        };
        assert_eq!((called, REPLACEMENT_CALLS.with(Cell::get)), (7.0, 1));
    }
}
