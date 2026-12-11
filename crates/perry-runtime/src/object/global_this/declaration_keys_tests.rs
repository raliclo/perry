//! The guard that keeps wpfacts' realm model and the runtime in step: the
//! own string keys of each live builtin prototype equal the keys the realm
//! declaration (`realm-v1.json`, the table wpfacts reads) gives it. A member
//! the runtime installs but the declaration omits makes a declared-chain walk
//! claim a lookup resolves further up than it does (`Error.prototype.valueOf`
//! was an own copy at run time and absent from the declaration).
use super::*;

fn own_string_keys(proto: f64) -> std::collections::BTreeSet<String> {
    let names = crate::object::js_object_get_own_property_names(proto);
    let names = crate::value::js_nanbox_get_pointer(names) as *const crate::array::ArrayHeader;
    (0..crate::array::js_array_length(names))
        .map(|i| {
            let s = crate::builtins::js_string_coerce(crate::array::js_array_get_f64(names, i));
            unsafe {
                let bytes = std::slice::from_raw_parts(
                    crate::string::string_data(s),
                    (*s).byte_len as usize,
                );
                String::from_utf8_lossy(bytes).into_owned()
            }
        })
        .collect()
}

#[test]
fn live_builtin_prototype_own_keys_equal_the_realm_declaration() {
    let _gc = crate::gc::GcSuppressScope::new();
    let realm: serde_json::Value =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/realm-v1.json")))
            .expect("realm-v1.json");
    let mut checked = 0usize;
    let mut mismatches = Vec::new();
    for decl in realm["declarations"].as_array().expect("declarations") {
        let name = decl["name"].as_str().expect("name");
        let Some(ctor) = name.strip_suffix(".prototype") else {
            continue;
        };
        if decl["kind"] != "prototype" || ctor.contains(['%', '.']) {
            continue;
        }
        // External families' members are their provider's (the stdlib's
        // streams install, not linked here): perry-stdlib's
        // `stream_prototypes_hold_the_declared_keys` checks them.
        if crate::object::BuiltinConstructorIdentity::for_name(ctor)
            .is_some_and(|identity| identity.declaration().external)
        {
            continue;
        }
        // `Headers.prototype`'s members are perry-stdlib's (installed through
        // the registered hook when the prototype is born, 7786ead768): without
        // a provider linked the runtime's own prototype holds the constructor
        // and tag only. perry-stdlib's `headers_prototype_holds_the_declared_keys`
        // checks the members.
        if ctor == "Headers" && !crate::object::global_fetch::headers_prototype_provider_linked() {
            continue;
        }
        let proto = builtin_prototype_value(ctor);
        if proto.to_bits() == crate::value::TAG_UNDEFINED {
            continue;
        }
        let declared: std::collections::BTreeSet<String> = decl["own_key_order"]
            .as_array()
            .expect("own_key_order")
            .iter()
            .map(|k| k.as_str().expect("key").to_string())
            .collect();
        let live = own_string_keys(proto);
        checked += 1;
        if live != declared {
            mismatches.push(format!(
                "{name}: runtime-only {:?}, declared-only {:?}",
                live.difference(&declared).collect::<Vec<_>>(),
                declared.difference(&live).collect::<Vec<_>>()
            ));
        }
    }
    assert!(checked >= 60, "only {checked} builtin prototypes resolved");
    assert!(
        mismatches.is_empty(),
        "{} of {checked} builtin prototypes differ from the realm declaration:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

fn js_key(key: &str) -> f64 {
    let s = crate::string::js_string_from_bytes(key.as_ptr(), key.len() as u32);
    crate::value::js_nanbox_string(s as i64)
}

fn field(obj: f64, key: &str) -> f64 {
    let s = crate::string::js_string_from_bytes(key.as_ptr(), key.len() as u32);
    crate::object::js_object_get_field_by_name_f64(
        crate::value::js_nanbox_get_pointer(obj) as *const crate::object::ObjectHeader,
        s,
    )
}

/// Own string keys of a live function, and whether `getOwnPropertyDescriptor`
/// finds its `prototype`: the two must agree, and equal the declaration.
fn function_keys(f: f64) -> (std::collections::BTreeSet<String>, bool) {
    let keys = own_string_keys(f);
    let desc = crate::object::js_object_get_own_property_descriptor(f, js_key("prototype"));
    (keys, desc.to_bits() != crate::value::TAG_UNDEFINED)
}

/// A built-in getter or setter is not a constructor (ECMA-262 10.3): every
/// install path births it without an own `prototype`, as the realm declares
/// (Map/Set `size`, the ArrayBuffer, TypedArray, DataView and RegExp
/// accessors, Intl.Locale's). The Proxy constructor has no `prototype`
/// (ECMA-262 28.2).
#[test]
fn live_builtin_accessor_functions_and_proxy_own_keys_equal_the_realm_declaration() {
    let _gc = crate::gc::GcSuppressScope::new();
    let realm: serde_json::Value =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/realm-v1.json")))
            .expect("realm-v1.json");
    let mut checked = Vec::new();
    let mut mismatches = Vec::new();
    let mut proxy = None;
    for decl in realm["declarations"].as_array().expect("declarations") {
        let name = decl["name"].as_str().expect("name");
        // Only functions carry `own_key_order` (exotic, namespace, constant,
        // alias and birth-site declarations have none).
        let declared = || -> std::collections::BTreeSet<String> {
            decl["own_key_order"]
                .as_array()
                .expect("own_key_order")
                .iter()
                .map(|k| k.as_str().expect("key").to_string())
                .collect()
        };
        if name == "Proxy" {
            proxy = Some(declared());
            continue;
        }
        let (accessor, slot) = match decl["kind"].as_str() {
            Some("getter") => (name.strip_suffix(".<get>"), "get"),
            Some("setter") => (name.strip_suffix(".<set>"), "set"),
            _ => continue,
        };
        let declared = declared();
        let Some((ctor, key)) = accessor.and_then(|a| a.split_once(".prototype.")) else {
            continue;
        };
        if ctor.contains(['%', '.', ':', '[']) || key.contains(['.', '[', '"']) {
            continue;
        }
        let proto = builtin_prototype_value(ctor);
        if proto.to_bits() == crate::value::TAG_UNDEFINED {
            continue;
        }
        let desc = crate::object::js_object_get_own_property_descriptor(proto, js_key(key));
        if desc.to_bits() == crate::value::TAG_UNDEFINED {
            continue;
        }
        let f = field(desc, slot);
        if !crate::value::JSValue::from_bits(f.to_bits()).is_pointer() {
            continue;
        }
        let (live, described) = function_keys(f);
        if live != declared || described != live.contains("prototype") {
            mismatches.push(format!(
                "{name}: live {live:?} (descriptor finds prototype: {described}), declared {declared:?}"
            ));
        }
        checked.push(name.to_string());
    }
    for must in [
        "Map.prototype.size.<get>",
        "Set.prototype.size.<get>",
        "ArrayBuffer.prototype.byteLength.<get>",
        "DataView.prototype.buffer.<get>",
        "RegExp.prototype.flags.<get>",
    ] {
        assert!(checked.iter().any(|c| c == must), "{must} was not reached");
    }
    let declared = proxy.expect("the realm declares Proxy");
    assert!(
        !declared.contains("prototype"),
        "Proxy declares an own prototype"
    );
    let ctor = field(crate::object::js_get_global_this(), "Proxy");
    let (live, described) = function_keys(ctor);
    if live != declared || described {
        mismatches.push(format!(
            "Proxy: live {live:?} (descriptor: {described}), declared {declared:?}"
        ));
    }
    assert!(
        mismatches.is_empty(),
        "{} built-in functions differ from the realm declaration:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

#[test]
fn live_iterator_realm_declarations_match_runtime() {
    let _gc = crate::gc::GcSuppressScope::new();
    let realm: serde_json::Value =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/realm-v1.json")))
            .expect("realm-v1.json");
    let decls: std::collections::BTreeMap<&str, &serde_json::Value> = realm["declarations"]
        .as_array()
        .expect("declarations")
        .iter()
        .map(|d| (d["name"].as_str().expect("name"), d))
        .collect();

    let own_keys_of = |decl: &serde_json::Value| -> std::collections::BTreeSet<String> {
        decl["own_key_order"]
            .as_array()
            .expect("own_key_order")
            .iter()
            .map(|k| k.as_str().expect("key").to_string())
            .collect()
    };

    // Materialize the global Iterator constructor and the iterator prototype tower.
    let iter_ctor = field(crate::object::js_get_global_this(), "Iterator");
    assert!(
        crate::value::JSValue::from_bits(iter_ctor.to_bits()).is_pointer(),
        "globalThis.Iterator must be materialized"
    );
    crate::object::iterator_prototypes::ensure_iterator_prototypes();
    let iter_proto = crate::value::js_nanbox_pointer(
        crate::object::iterator_prototypes::ITERATOR_PROTOTYPE_PTR
            .load(std::sync::atomic::Ordering::Acquire),
    );
    let helper_proto = crate::value::js_nanbox_pointer(
        crate::object::iterator_prototypes::ITERATOR_HELPER_PROTOTYPE_PTR
            .load(std::sync::atomic::Ordering::Acquire),
    );
    let wrap_proto = crate::value::js_nanbox_pointer(
        crate::object::iterator_prototypes::WRAP_FOR_VALID_ITERATOR_PROTOTYPE_PTR
            .load(std::sync::atomic::Ordering::Acquire),
    );

    // 1. %Global% exposes Iterator; Iterator constructor declares prototype -> %IteratorPrototype%
    //    and static methods from and concat.
    let global_decl = decls.get("%Global%").expect("%Global% declared");
    assert!(
        global_decl["properties"]
            .as_array()
            .expect("global properties")
            .iter()
            .any(|p| p["key"] == "Iterator"
                && p["value"]["kind"] == "reference"
                && p["value"]["value"] == "Iterator"),
        "%Global% must declare Iterator = ref(Iterator)"
    );
    let iter_ctor_decl = decls
        .get("Iterator")
        .expect("Iterator constructor must be declared in realm-v1.json");
    assert_eq!(iter_ctor_decl["kind"], "constructor");
    assert_eq!(own_string_keys(iter_ctor), own_keys_of(iter_ctor_decl));
    assert!(
        iter_ctor_decl["properties"]
            .as_array()
            .expect("Iterator properties")
            .iter()
            .any(|p| p["key"] == "prototype"
                && p["value"]["kind"] == "reference"
                && p["value"]["value"] == "%IteratorPrototype%"),
        "Iterator.prototype must reference %IteratorPrototype%"
    );
    for method in ["Iterator.from", "Iterator.concat"] {
        assert_eq!(
            decls
                .get(method)
                .and_then(|d| d["kind"].as_str()),
            Some("method"),
            "{method} must be declared as a method"
        );
    }

    // 2. %IteratorPrototype%: own string keys match live, and @@toStringTag is an accessor.
    let iter_proto_decl = decls
        .get("%IteratorPrototype%")
        .expect("%IteratorPrototype% declared");
    assert_eq!(own_string_keys(iter_proto), own_keys_of(iter_proto_decl));
    let tag_prop = iter_proto_decl["properties"]
        .as_array()
        .expect("%IteratorPrototype% properties")
        .iter()
        .find(|p| p["symbol"] == true && p["key"] == "@@toStringTag")
        .expect("%IteratorPrototype%[@@toStringTag] declared");
    assert_eq!(
        tag_prop["get"].as_str(),
        Some("%IteratorPrototype%[\"@@toStringTag\"].<get>"),
        "%IteratorPrototype%[@@toStringTag] must declare its getter"
    );
    assert_eq!(
        tag_prop["set"].as_str(),
        Some("%IteratorPrototype%[\"@@toStringTag\"].<set>"),
        "%IteratorPrototype%[@@toStringTag] must declare its setter"
    );
    assert_eq!(
        decls
            .get("%IteratorPrototype%[\"@@toStringTag\"].<get>")
            .and_then(|d| d["kind"].as_str()),
        Some("getter")
    );
    assert_eq!(
        decls
            .get("%IteratorPrototype%[\"@@toStringTag\"].<set>")
            .and_then(|d| d["kind"].as_str()),
        Some("setter")
    );

    // 3. %IteratorHelperPrototype%: extends %IteratorPrototype%, own string keys = {next, return}
    //    (no throw), and both methods are declared.
    let helper_decl = decls
        .get("%IteratorHelperPrototype%")
        .expect("%IteratorHelperPrototype% must be declared in realm-v1.json");
    assert_eq!(helper_decl["kind"], "prototype");
    assert_eq!(helper_decl["prototype"], "%IteratorPrototype%");
    assert_eq!(own_string_keys(helper_proto), own_keys_of(helper_decl));
    assert!(!own_keys_of(helper_decl).contains("throw"));
    for method in [
        "%IteratorHelperPrototype%.next",
        "%IteratorHelperPrototype%.return",
    ] {
        assert_eq!(
            decls.get(method).and_then(|d| d["kind"].as_str()),
            Some("method"),
            "{method} must be declared as a method"
        );
    }

    // 4. %WrapForValidIteratorPrototype%: extends %IteratorPrototype%, own string keys = {next, return},
    //    and both methods are declared.
    let wrap_decl = decls
        .get("%WrapForValidIteratorPrototype%")
        .expect("%WrapForValidIteratorPrototype% must be declared in realm-v1.json");
    assert_eq!(wrap_decl["kind"], "prototype");
    assert_eq!(wrap_decl["prototype"], "%IteratorPrototype%");
    assert_eq!(own_string_keys(wrap_proto), own_keys_of(wrap_decl));
    for method in [
        "%WrapForValidIteratorPrototype%.next",
        "%WrapForValidIteratorPrototype%.return",
    ] {
        assert_eq!(
            decls.get(method).and_then(|d| d["kind"].as_str()),
            Some("method"),
            "{method} must be declared as a method"
        );
    }
}
