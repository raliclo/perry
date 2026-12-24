//! `dispatched_object_lacks_method` turns a call that gave `undefined` into a
//! TypeError when the object has no such member. So every name that a dispatch
//! table answers for an instance, or for a package that Perry implements, must
//! read as a member (#17631).
use super::*;

const TABLES: &[&str] = &[
    include_str!("../native_module_dispatch/dispatch_a_c.rs"),
    include_str!("../native_module_dispatch/dispatch_d_i.rs"),
    include_str!("../native_module_dispatch/dispatch_m_p.rs"),
    include_str!("../native_module_dispatch/dispatch_q_u.rs"),
    include_str!("../native_module_dispatch/dispatch_util.rs"),
    include_str!("../native_module_dispatch/dispatch_v_z.rs"),
];

/// `"a" | "b"` at the start of `text`, and what follows it.
fn alternatives(text: &str) -> Option<(Vec<&str>, &str)> {
    let mut names = Vec::new();
    let mut rest = text.trim_start();
    loop {
        let (name, after) = rest.strip_prefix('"')?.split_once('"')?;
        names.push(name);
        rest = after.trim_start();
        match rest.strip_prefix('|') {
            Some(next) => rest = next.trim_start(),
            None => return Some((names, rest)),
        }
    }
}

/// Every `("module", "name")` pattern of the tables.
fn dispatched() -> Vec<(&'static str, &'static str)> {
    let mut out = Vec::new();
    for table in TABLES {
        for (at, _) in table.match_indices('(') {
            let Some((modules, rest)) = alternatives(&table[at + 1..]) else {
                continue;
            };
            let Some((names, rest)) = rest.strip_prefix(',').and_then(alternatives) else {
                continue;
            };
            if rest.starts_with(')') {
                // `("node:http", "http")` maps a specifier, it calls nothing.
                for module in modules.iter().filter(|m| !m.starts_with("node:")) {
                    out.extend(names.iter().map(|name| (*module, *name)));
                }
            }
        }
    }
    out
}

/// `None` for the object of a Node module: its members are read before any
/// dispatch.
fn lacks(tag: &str, name: &str) -> Option<bool> {
    // SAFETY: the tag outlives the call; the callers hold collection.
    unsafe {
        let object = crate::object::js_create_native_module_namespace(tag.as_ptr(), tag.len());
        (!crate::object::native_module::is_module_namespace_value(object))
            .then(|| dispatched_object_lacks_method(object, name))
    }
}

#[test]
fn every_dispatched_name_of_an_instance_reads_as_a_member() {
    let _lock = crate::gc::global_side_table_test_lock();
    let _no_move = crate::gc::GcSuppressScope::new();
    crate::gc::initialize_runtime_fixture();
    crate::object::js_get_global_this();
    crate::object::native_module_registry::js_nm_install_all();
    let pairs = dispatched();
    assert!(pairs.len() > 500, "the tables parse: {}", pairs.len());
    let mut asked = Vec::new();
    let mut unread = Vec::new();
    for (tag, name) in pairs {
        match lacks(tag, name) {
            None => {}
            Some(false) => asked.push(tag),
            Some(true) => unread.push(format!("{tag}: {name}")),
        }
    }
    assert!(
        unread.is_empty(),
        "these are undefined here and callable in Node: {unread:?}"
    );
    for tag in ["perf_observer", "v8.GCProfiler"] {
        assert!(asked.contains(&tag), "{tag} is asked");
        assert_eq!(lacks(tag, "nope"), Some(true), "{tag}.nope");
    }
    assert_eq!(lacks("path", "nope"), None);
}
