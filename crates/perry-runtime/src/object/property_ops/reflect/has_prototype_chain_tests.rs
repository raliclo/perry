//! `Reflect.has` past the own check is the prototype's [[HasProperty]]
//! (ECMA-262 OrdinaryHasProperty, #16409): a Proxy prototype answers through
//! its `has` trap with no `get`, and an inherited property whose value is
//! `undefined` is present.
use super::*;

per_test_global! {
    static HAS_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static GET_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
}

extern "C" fn has_trap(
    _closure: *const crate::closure::ClosureHeader,
    _this: crate::closure::JsThis,
    _target: f64,
    _key: f64,
) -> f64 {
    HAS_CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    f64::from_bits(crate::value::TAG_TRUE)
}

extern "C" fn get_trap(
    _closure: *const crate::closure::ClosureHeader,
    _this: crate::closure::JsThis,
    _target: f64,
    _key: f64,
    _receiver: f64,
) -> f64 {
    GET_CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    7.0
}

fn key(name: &[u8]) -> f64 {
    crate::value::js_nanbox_string(crate::string::js_string_from_bytes(
        name.as_ptr(),
        name.len() as u32,
    ) as i64)
}

fn object() -> f64 {
    crate::value::js_nanbox_pointer(crate::object::js_object_alloc(0, 0) as i64)
}

fn object_with_prototype(proto: f64) -> f64 {
    let obj = object();
    crate::object::js_object_set_prototype_of(obj, proto);
    obj
}

#[test]
fn an_object_whose_prototype_is_a_proxy_asks_the_has_trap() {
    let _lock = crate::gc::global_side_table_test_lock();
    crate::gc::gc_init();
    let _triggers = crate::gc::GcTriggerThresholdTestGuard::suppress_automatic_triggers();
    let handler = object();
    for (name, trap) in [
        (b"has".as_slice(), crate::fn_info!(has_trap, 2)),
        (b"get".as_slice(), crate::fn_info!(get_trap, 3)),
    ] {
        let trap =
            crate::value::js_nanbox_pointer(crate::closure::js_closure_alloc(trap, 0) as i64);
        js_reflect_set(handler, key(name), trap, handler);
    }
    let proxy = crate::proxy_hooks::proxy_new(object(), handler);
    let child = object_with_prototype(proxy);
    HAS_CALLS.store(0, std::sync::atomic::Ordering::SeqCst);
    GET_CALLS.store(0, std::sync::atomic::Ordering::SeqCst);
    let found = js_reflect_has(child, key(b"x"));
    assert_eq!(found.to_bits(), TAG_TRUE, "the has trap answers true");
    assert_eq!(
        HAS_CALLS.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "has runs once"
    );
    assert_eq!(
        GET_CALLS.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "get never runs"
    );
}

#[test]
fn an_inherited_undefined_value_is_present() {
    let _lock = crate::gc::global_side_table_test_lock();
    crate::gc::gc_init();
    let _triggers = crate::gc::GcTriggerThresholdTestGuard::suppress_automatic_triggers();
    let proto = object();
    js_reflect_set(proto, key(b"cause"), f64::from_bits(TAG_UNDEFINED), proto);
    let child = object_with_prototype(proto);
    let grandchild = object_with_prototype(child);
    assert_eq!(js_reflect_has(child, key(b"cause")).to_bits(), TAG_TRUE);
    assert_eq!(
        js_reflect_has(grandchild, key(b"cause")).to_bits(),
        TAG_TRUE
    );
    assert_ne!(
        js_reflect_has(grandchild, key(b"absent")).to_bits(),
        TAG_TRUE
    );
}

#[test]
fn an_exotic_receiver_inherits_an_undefined_value_and_asks_a_proxy_has_trap() {
    let _lock = crate::gc::global_side_table_test_lock();
    crate::gc::gc_init();
    let _triggers = crate::gc::GcTriggerThresholdTestGuard::suppress_automatic_triggers();
    let receivers: [(&str, fn() -> f64); 4] = [
        ("array", || {
            crate::value::js_nanbox_pointer(crate::array::js_array_alloc(0) as i64)
        }),
        ("map", || {
            crate::value::js_nanbox_pointer(crate::map::js_map_alloc(0) as i64)
        }),
        ("date", || crate::date::js_date_new()),
        ("error", || {
            crate::value::js_nanbox_pointer(crate::error::js_error_new() as i64)
        }),
    ];
    let handler = object();
    for (name, trap) in [
        (b"has".as_slice(), crate::fn_info!(has_trap, 2)),
        (b"get".as_slice(), crate::fn_info!(get_trap, 3)),
    ] {
        let trap =
            crate::value::js_nanbox_pointer(crate::closure::js_closure_alloc(trap, 0) as i64);
        js_reflect_set(handler, key(name), trap, handler);
    }
    for (label, make) in receivers {
        let proto = object();
        js_reflect_set(proto, key(b"u"), f64::from_bits(TAG_UNDEFINED), proto);
        let receiver = make();
        crate::object::js_object_set_prototype_of(receiver, proto);
        assert_eq!(
            js_reflect_has(receiver, key(b"u")).to_bits(),
            TAG_TRUE,
            "{label}: Reflect.has"
        );
        assert_eq!(
            crate::object::js_in_operator(receiver, key(b"u")).to_bits(),
            TAG_TRUE,
            "{label}: in"
        );

        let proxy = crate::proxy_hooks::proxy_new(object(), handler);
        let receiver = make();
        crate::object::js_object_set_prototype_of(receiver, proxy);
        HAS_CALLS.store(0, std::sync::atomic::Ordering::SeqCst);
        GET_CALLS.store(0, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(
            js_reflect_has(receiver, key(b"zz")).to_bits(),
            TAG_TRUE,
            "{label}: trap"
        );
        assert_eq!(
            HAS_CALLS.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "{label}: has runs once"
        );
        assert_eq!(
            GET_CALLS.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "{label}: get never runs"
        );
    }
}
