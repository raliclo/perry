//! A site's kept answer: it is used while true and void after each change.
//! With arm 0 no answer is kept, and only the values are checked.
use super::*;

fn on_a_fresh_thread(body: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(body)
        .expect("spawn the test thread")
        .join()
        .expect("the test thread panicked");
}

unsafe fn atom(key: &str) -> (u64, u64) {
    let hash = crate::object::key_bytes_hash(key.as_ptr(), key.len());
    let a = crate::string::js_string_pool_atom(key.as_ptr(), key.len() as u32, hash, 0);
    (STRING_TAG | a as u64, hash)
}

unsafe fn set(obj: usize, key: &str, value: f64) {
    crate::object::js_object_set_field_by_name(
        obj as *mut ObjectHeader,
        (atom(key).0 & POINTER_MASK) as *const crate::StringHeader,
        value,
    );
}

unsafe fn create(proto: usize) -> usize {
    let proto = f64::from_bits(POINTER_TAG | proto as u64);
    (crate::object::js_object_create(proto).to_bits() & POINTER_MASK) as usize
}

fn empty() -> ReadSite {
    // SAFETY: a site is plain words, zero at start.
    unsafe { std::mem::zeroed() }
}

/// What the compiled check does, as a value and whether the site answered.
unsafe fn read(site: &mut ReadSite, obj: usize, key: &str) -> (f64, bool) {
    let o = obj as *const ObjectHeader;
    if site.misses < READ_SITE_MISSES {
        let epoch = crate::agent_ptrs::read(AGENT_PTR_READ_EPOCH).addr();
        let value = site.first.answer(o, (*o).parent_class_id, epoch);
        if value != TAG_HOLE {
            return (f64::from_bits(value), true);
        }
    }
    let (bits, hash) = atom(key);
    let biased = obj as i64 - perry_abi::RECEIVER_HANDLE_FLOOR as i64;
    let dir = crate::object::shapes::ordinary_dir_addr();
    (perry_probe_get_keep(dir, biased, bits, hash, site), false)
}

#[test]
fn an_answer_is_kept_until_its_prototype_changes() {
    on_a_fresh_thread(|| unsafe {
        let _no_move = crate::gc::GcSuppressScope::new();
        let _ = crate::object::js_get_global_this();
        let undefined = crate::value::TAG_UNDEFINED;
        let g = crate::object::js_object_alloc(0, 4) as usize;
        set(g, "far", 1.0);
        let p = create(g);
        set(p, "near", 2.0);
        let o = create(p);
        set(o, "own", 3.0);
        let (mut inherited, mut absent) = (empty(), empty());
        let kinds = [READ_CACHE_INHERITED, READ_CACHE_ABSENT].map(|k| READ_CACHE & k != 0);
        let twice = |site: &mut ReadSite, key: &str| (read(site, o, key).0, read(site, o, key));

        assert_eq!(twice(&mut inherited, "far"), (1.0, (1.0, kinds[0])));
        let (first, (second, kept)) = twice(&mut absent, "none");
        assert_eq!((first.to_bits(), second.to_bits()), (undefined, undefined));
        assert_eq!(kept, kinds[1]);

        // A store to the holder is seen through the kept place.
        set(g, "far", 4.0);
        assert_eq!(read(&mut inherited, o, "far").0, 4.0);
        // A nearer holder, and a key that was absent.
        set(p, "far", 5.0);
        assert_eq!(read(&mut inherited, o, "far"), (5.0, false));
        set(g, "none", 6.0);
        assert_eq!(read(&mut absent, o, "none"), (6.0, false));
        // More keys than the holder has places inside: its buffer grows.
        for i in 0..40 {
            set(g, &format!("grow{i}"), f64::from(i));
            assert_eq!(read(&mut absent, o, "none").0, 6.0);
        }
        // An own key takes another layout.
        set(o, "far", 7.0);
        assert_eq!(read(&mut inherited, o, "far").0, 7.0);
    });
}

/// Four layouts at one site, then a change of their prototype.
#[test]
fn a_site_answers_for_several_layouts() {
    on_a_fresh_thread(|| unsafe {
        let _no_move = crate::gc::GcSuppressScope::new();
        let _ = crate::object::js_get_global_this();
        let p = crate::object::js_object_alloc(0, 4) as usize;
        set(p, "up", 1.0);
        let objects: Vec<usize> = (0..6)
            .map(|i| {
                let o = create(p);
                set(o, &format!("own{i}"), 0.0);
                o
            })
            .collect();
        let mut site = empty();
        for round in 0..4 {
            for &o in &objects[..4] {
                assert_eq!(read(&mut site, o, "up").0, 1.0, "round {round}");
            }
        }
        if READ_CACHE & READ_CACHE_WAYS != 0 {
            assert_eq!(site.misses, 0);
            assert!(site.more.iter().all(|w| w.epoch != 0));
        }
        set(p, "other", 0.0);
        set(p, "up", 2.0);
        for _ in 0..8 {
            for &o in &objects {
                assert_eq!(read(&mut site, o, "up").0, 2.0);
            }
        }
    });
}

#[test]
fn another_agent_never_matches_a_site() {
    on_a_fresh_thread(|| {
        let _ = crate::object::js_get_global_this();
        let epoch = crate::agent_ptrs::read_epoch_for_keeping();
        let other = std::thread::spawn(|| {
            let before = crate::agent_ptrs::read(AGENT_PTR_READ_EPOCH).addr();
            (before, crate::agent_ptrs::read_epoch_for_keeping())
        });
        let (before, kept) = other.join().expect("the other agent");
        assert_eq!(before, READ_EPOCH_NONE);
        assert!(kept != epoch && kept > READ_EPOCH_NONE);
        if READ_CACHE != 0 {
            crate::agent_ptrs::void_kept_reads();
            assert_ne!(crate::agent_ptrs::read_epoch_for_keeping(), epoch);
        }
    });
}

/// The table answers as the walk, before and after a change.
#[test]
fn the_table_follows_a_change() {
    on_a_fresh_thread(|| unsafe {
        let _no_move = crate::gc::GcSuppressScope::new();
        let _ = crate::object::js_get_global_this();
        let p = crate::object::js_object_alloc(0, 4) as usize;
        set(p, "k", 1.0);
        let o = create(p);
        let (bits, hash) = atom("k");
        let dir = crate::object::shapes::ordinary_dir_addr();
        let get = || {
            let biased = o as i64 - perry_abi::RECEIVER_HANDLE_FLOOR as i64;
            perry_probe_get(dir, biased, bits, hash)
        };
        assert_eq!((get(), get()), (1.0, 1.0));
        let row = row_of((*(o as *const ObjectHeader)).parent_class_id, hash).get();
        assert_eq!(row.key_bits == bits, READ_CACHE & READ_CACHE_TABLE != 0);
        set(p, "k", 2.0);
        assert_eq!(get(), 2.0);
        let (key, _) = atom("k");
        let key = (key & POINTER_MASK) as *mut crate::StringHeader;
        crate::object::js_object_delete_field(p as *mut ObjectHeader, key);
        assert_eq!(get().to_bits(), crate::value::TAG_UNDEFINED);
    });
}
