//! A kept answer is used while true and void after each change. With arm 0 no
//! answer is kept, and only the values are checked.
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

/// The read, and whether the table held its answer before it.
unsafe fn read(obj: usize, key: &str) -> (f64, bool) {
    let (bits, hash) = atom(key);
    let word = (*(obj as *const ObjectHeader)).parent_class_id;
    let row = row_of(word, hash).get();
    let epoch = crate::agent_ptrs::read(AGENT_PTR_READ_EPOCH).addr();
    let kept = row.word == word && row.key_bits == bits && row.epoch == epoch && row.at != 0;
    let biased = obj as i64 - perry_abi::RECEIVER_HANDLE_FLOOR as i64;
    let dir = crate::object::shapes::ordinary_dir_addr();
    (perry_probe_get(dir, biased, bits, hash), kept)
}

#[test]
fn an_answer_is_kept_until_its_prototype_changes() {
    on_a_fresh_thread(|| unsafe {
        let _no_move = crate::gc::GcSuppressScope::new();
        let _ = crate::object::js_get_global_this();
        let undefined = f64::from_bits(crate::value::TAG_UNDEFINED).to_bits();
        let g = crate::object::js_object_alloc(0, 4) as usize;
        set(g, "far", 1.0);
        let p = create(g);
        set(p, "near", 2.0);
        let o = create(p);
        set(o, "own", 3.0);

        assert_eq!(read(o, "far"), (1.0, false));
        assert_eq!(read(o, "far"), (1.0, on()));
        assert_eq!(read(o, "none").0.to_bits(), undefined);
        let (value, kept) = read(o, "none");
        assert_eq!((value.to_bits(), kept), (undefined, on()));

        // A store to the holder is seen through the kept place.
        set(g, "far", 4.0);
        assert_eq!(read(o, "far").0, 4.0);
        // A nearer holder, and a key that was absent.
        set(p, "far", 5.0);
        assert_eq!(read(o, "far"), (5.0, false));
        set(g, "none", 6.0);
        assert_eq!(read(o, "none"), (6.0, false));
        // More keys than the holder has places inside: its buffer grows.
        for i in 0..40 {
            set(g, &format!("grow{i}"), f64::from(i));
            assert_eq!(read(o, "none").0, 6.0);
        }
        // An own key takes another layout.
        set(o, "far", 7.0);
        assert_eq!(read(o, "far").0, 7.0);
        let (key, _) = atom("far");
        let key = (key & POINTER_MASK) as *mut crate::StringHeader;
        crate::object::js_object_delete_field(p as *mut ObjectHeader, key);
        let q = create(p);
        assert_eq!((read(q, "far").0, read(q, "far").0), (4.0, 4.0));
    });
}

/// Rule 6: a prototype that keeps changing answers rightly, is kept no more,
/// and leaves the answers of other prototypes alone.
#[test]
fn a_prototype_that_keeps_changing_is_left_out() {
    on_a_fresh_thread(|| unsafe {
        let _no_move = crate::gc::GcSuppressScope::new();
        let _ = crate::object::js_get_global_this();
        let calm = crate::object::js_object_alloc(0, 4) as usize;
        set(calm, "up", 1.0);
        let busy = crate::object::js_object_alloc(0, 4) as usize;
        set(busy, "up", 2.0);
        let (a, b) = (create(calm), create(busy));
        read(b, "up");
        for i in 0..2 * CHANGES {
            set(busy, &format!("k{i}"), f64::from(i));
            assert_eq!(read(b, "up").0, 2.0);
            assert_eq!(read(b, &format!("k{i}")).0, f64::from(i));
        }
        assert_eq!(read(b, "up"), (2.0, false));
        read(a, "up");
        set(busy, "last", 0.0);
        set(busy, "up", 3.0);
        assert_eq!(read(a, "up"), (1.0, on()));
        assert_eq!(read(b, "up"), (3.0, false));
    });
}

#[test]
fn an_epoch_is_given_out_once() {
    on_a_fresh_thread(|| {
        let _ = crate::object::js_get_global_this();
        let none = crate::codegen_abi::READ_EPOCH_NONE;
        let epoch = crate::agent_ptrs::read_epoch_for_keeping();
        let other = std::thread::spawn(|| {
            let before = crate::agent_ptrs::read(AGENT_PTR_READ_EPOCH).addr();
            (before, crate::agent_ptrs::read_epoch_for_keeping())
        });
        let (before, kept) = other.join().expect("the other agent");
        assert_eq!(before, none);
        assert!(kept != epoch && kept > none);
        if READ_TABLE != 0 {
            crate::agent_ptrs::void_kept_reads();
            assert_ne!(crate::agent_ptrs::read_epoch_for_keeping(), epoch);
        }
    });
}
