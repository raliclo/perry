//! A layout that lists a class's private elements as optional (#11791): the
//! brand and each field are absent until their definition fills the slot,
//! and the object keeps its layout word throughout.
use super::*;
use crate::object::*;

const CID: u32 = 62_620;

runtime_atom!(
    P_BRAND,
    "#<perry:private-value:62620:[[Brand]]>",
    "233c70657272793a707269766174652d76616c75653a36323632303a5b5b4272616e645d5d3e"
);
runtime_atom!(
    P_X,
    "#<perry:private-value:62620:#x>",
    "233c70657272793a707269766174652d76616c75653a36323632303a23783e"
);
runtime_atom!(
    P_PUB,
    "private_elements_pub",
    "707269766174655f656c656d656e74735f707562"
);

const PRIVATE: u8 =
    crate::object::key_attrs::ENTRY_OPTIONAL | crate::object::key_attrs::PRIVATE_FIELD_ENTRY;

runtime_layout!(
    PRIVATE_ELEMENTS, untyped,
    0x7f000019,
    0,
    crate::object::layout_desc::LAYOUT_PROTO_OBJECT,
    [
        P_BRAND @ 2 => PRIVATE,
        P_X @ 0 => PRIVATE,
        P_PUB @ 1 => crate::object::key_attrs::ENTRY_OPTIONAL,
    ]
);

fn has(value: f64, name: &str, kind: u32) -> bool {
    js_private_brand_check(value, value, CID, name.as_ptr(), name.len() as u32, kind, 0).to_bits()
        == crate::value::TAG_TRUE
}

unsafe fn guard(value: f64, site: &mut u64) -> f64 {
    js_private_method_guard(value, value, CID, b"#m".as_ptr(), 2, site)
}

fn add_x(value: f64, x: f64) {
    let key = crate::string::js_string_from_bytes(b"#x".as_ptr(), 2);
    js_private_field_add(value, CID, crate::value::js_nanbox_string(key as i64), x);
}

#[test]
fn a_layouts_private_elements_are_present_once_defined() {
    crate::gc::initialize_runtime_fixture();
    let _no_move = crate::gc::GcSuppressScope::new();
    unsafe {
        let born = || {
            let obj = crate::object::layout_desc::perry_alloc_layout(PRIVATE_ELEMENTS::desc());
            (obj, crate::value::js_nanbox_pointer(obj as i64))
        };
        let (obj, value) = born();
        let (bare_obj, bare) = born();
        let word = (*obj).parent_class_id;
        for _ in 0..2 {
            assert!(!has(value, "#m", 1), "no brand at birth");
            assert!(!has(value, "#x", 0), "no field at birth");
        }

        js_private_brand_add(value, CID);
        assert_eq!((*obj).parent_class_id, word, "the brand keeps the layout");
        for _ in 0..2 {
            assert!(has(value, "#m", 1));
            assert!(!has(value, "#x", 0), "the brand is not the field");
            assert!(!has(bare, "#m", 1), "a cached proof reads each object");
        }

        // Twice: once by the located key, once by its cached slot.
        for (o, v, x) in [(obj, value, 4.0), (bare_obj, bare, 5.0)] {
            add_x(v, x);
            assert_eq!((*o).parent_class_id, word, "the field keeps the layout");
            assert!(has(v, "#x", 0));
            assert_eq!(js_object_get_field(o, 0).as_number(), x);
        }
        assert!(!has(bare, "#m", 1), "the field is not the brand");

        // The site word of a method guard names the brand's slot, so a hit
        // needs the brand of the object at hand.
        let mut site = 0u64;
        assert_eq!(guard(value, &mut site).to_bits(), value.to_bits());
        assert_eq!(site as u32, word);
        assert_eq!(
            (site >> 32) as u32,
            crate::object::header::meta_form_slot_off(2),
            "the brand's slot offset"
        );
        assert_eq!(guard(value, &mut site).to_bits(), value.to_bits());

        // No reflection lists an element, and a key add keeps them.
        js_object_set_field_by_name(obj, P_PUB.string, 7.0);
        let keys = js_object_keys(obj);
        assert_eq!(crate::array::js_array_length(keys), 1);
        let other = crate::string::intern_ascii_literal(b"private_elements_other");
        js_object_set_field_by_name(obj, other, 8.0);
        assert!(has(value, "#m", 1) && has(value, "#x", 0));
        assert!(!has(bare, "#m", 1) && has(bare, "#x", 0));
    }
}

/// An object that leaves its layout for an overflow table keeps the brand it
/// has, and the proof of it says nothing about another object with a table.
#[test]
fn a_brand_in_an_overflow_table_is_the_objects_own() {
    crate::gc::initialize_runtime_fixture();
    let _no_move = crate::gc::GcSuppressScope::new();
    unsafe {
        let born = |branded: bool| {
            let obj = crate::object::layout_desc::perry_alloc_layout(PRIVATE_ELEMENTS::desc());
            let value = crate::value::js_nanbox_pointer(obj as i64);
            if branded {
                js_private_brand_add(value, CID);
            }
            crate::object::overflow::ensure(obj);
            (obj, value)
        };
        let (owner_obj, owner) = born(true);
        let (other_obj, other) = born(false);
        assert_eq!(
            (*owner_obj).parent_class_id,
            (*other_obj).parent_class_id,
            "the fixture shares one word"
        );
        let mut site = 0u64;
        for _ in 0..2 {
            assert_eq!(guard(owner, &mut site).to_bits(), owner.to_bits());
            assert_eq!(site, 0, "no site keeps the proof");
            assert!(has(owner, "#m", 1));
            assert!(!has(other, "#m", 1));
        }
        js_private_brand_add(other, CID);
        assert!(has(other, "#m", 1) && has(owner, "#m", 1));
    }
}
