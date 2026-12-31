
/// Temporary: which births give a short prototype list without an index.
#[test]
fn variants_of_a_birth() {
    on_a_fresh_thread(|| unsafe {
        use crate::object::{class_registry as cr, prototype_chain as chain};
        let _ = crate::object::js_get_global_this();
        let _no_move = crate::gc::GcSuppressScope::new();
        let names = ["w_a", "w_b", "w_c", "w_d", "w_e", "w_f"];
        for birth in ["null", "literal", "plain", "created", "alloc"] {
            for link in ["create", "user", "class"] {
                for late in [false, true] {
                    let p = match birth {
                        "null" => crate::object::js_object_alloc_null_proto(0, 0),
                        "literal" => (crate::object::alloc_basic::js_object_literal_prototype_birth().to_bits() & POINTER_MASK) as *mut ObjectHeader,
                        "plain" => crate::object::alloc_basic::js_object_alloc_plain(0),
                        "created" => create(crate::object::js_object_alloc(0, 0) as usize) as *mut ObjectHeader,
                        _ => crate::object::js_object_alloc(0, 0),
                    };
                    let fill = || for (i, n) in names.iter().enumerate() { set(p as usize, n, i as f64 + 0.5); };
                    if !late { fill(); }
                    let bits = POINTER_TAG | p as u64;
                    let o = match link {
                        "create" => create(p as usize),
                        "user" => {
                            let o = crate::object::js_object_alloc(0, 0) as usize;
                            chain::object_set_user_prototype(o, bits);
                            o
                        }
                        _ => {
                            let cid = cr::prototype_objects::alloc_synthetic_class_id();
                            cr::class_prototype_object_root_store(cid, p);
                            let o = crate::object::js_object_alloc(cid, 0) as usize;
                            chain::object_link_class_default_prototype(o, bits);
                            o
                        }
                    };
                    if late { fill(); }
                    let dir = super::super::test_dir();
                    let hash = |k: u64| crate::string::property_atom_hash((k & POINTER_MASK) as *const _);
                    let last = atom(names[5]);
                    let biased = o.wrapping_sub(perry_abi::RECEIVER_HANDLE_FLOOR) as i64;
                    let v = perry_probe_get(dir, biased, last, hash(last));
                    let r = record_of(dir, LayoutWord((*p).parent_class_id));
                    let d = desc_of(p);
                    let loads: Vec<String> = if d.is_null() { vec!["no desc".into()] } else {
                        names.iter().map(|n| match ChainDesc::lookup(d, atom(n), hash(atom(n))) {
                            Found::Hit(e) => format!("{:x}", (*e).load),
                            _ => "?".into(),
                        }).collect()
                    };
                    eprintln!("VARIANT birth={birth} link={link} late={late} index={} live={} bound={} gen={:x} kind={:?} proto={:x} loads={loads:?} v={v}",
                        probe_word(r) & !PROBE_FLAGS != 0, (*r).live_inline_slot_count, (*r).position_bound_raw(), (*r).semantic_generation, (*r).object_kind(), (*r).proto_id);
                }
            }
        }
    });
}
