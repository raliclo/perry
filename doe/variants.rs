
/// Temporary: what gives a short prototype list an index.
#[test]
fn variants_of_a_short_list() {
    on_a_fresh_thread(|| unsafe {
        let _ = crate::object::js_get_global_this();
        let _no_move = crate::gc::GcSuppressScope::new();
        let names = ["v_a", "v_b", "v_c", "v_d", "v_e", "v_f"];
        for slots in [0u32, 1, 2, 4] {
            for plain in [false, true] {
                for keys in [1usize, 3, 6] {
                    for late in [false, true] {
                        let p = crate::object::js_object_alloc(0, slots);
                        if plain {
                            crate::object::mark_object_plain_ordinary(p);
                        }
                        let mut o = if late { create(p as usize) } else { 0 };
                        for (i, name) in names[..keys].iter().enumerate() {
                            set(p as usize, name, i as f64 + 0.5);
                        }
                        if !late {
                            o = create(p as usize);
                        }
                        let dir = super::super::test_dir();
                        let hash = |k: u64| crate::string::property_atom_hash((k & POINTER_MASK) as *const _);
                        let last = atom(names[keys - 1]);
                        let biased = o.wrapping_sub(perry_abi::RECEIVER_HANDLE_FLOOR) as i64;
                        let v = perry_probe_get(dir, biased, last, hash(last));
                        let r = record_of(dir, LayoutWord((*p).parent_class_id));
                        let d = desc_of(p);
                        let loads: Vec<String> = if d.is_null() {
                            vec!["no desc".into()]
                        } else {
                            names[..keys]
                                .iter()
                                .map(|n| match ChainDesc::lookup(d, atom(n), hash(atom(n))) {
                                    Found::Hit(e) => format!("{:x}", (*e).load),
                                    _ => "?".into(),
                                })
                                .collect()
                        };
                        eprintln!(
                            "VARIANT slots={slots} plain={plain} keys={keys} late={late} index={} live={} bound={} loads={loads:?} v={v}",
                            probe_word(r) & !PROBE_FLAGS != 0,
                            (*r).live_inline_slot_count,
                            (*r).position_bound_raw()
                        );
                    }
                }
            }
        }
    });
}
