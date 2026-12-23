use super::*;
use perry_ffi::{alloc_bigint_from_str, bigint_value};
use rusqlite::Connection;

/// `typeof` and `quote` of the value each parameter binds.
fn bound(value: JsValue) -> (String, String) {
    let conn = Connection::open_in_memory().unwrap();
    conn.query_row(
        "SELECT typeof(v), quote(v) FROM (SELECT ? AS v)",
        [parameter_value(value).unwrap()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap()
}

#[test]
fn a_string_binds_text_however_the_runtime_stores_it() {
    perry_ffi::initialize_runtime_fixture();
    // Up to five bytes after the tag 0x7FF9 and a length byte, low byte first.
    let inline = |text: &str| {
        let bytes = text.bytes().rev().fold(0, |all, b| all << 8 | u64::from(b));
        let value = JsValue::from_bits(0x7FF9 << 48 | (text.len() as u64) << 40 | bytes);
        assert!(value.is_short_string());
        assert_eq!(value.to_owned_string().as_deref(), Some(text));
        value
    };
    for text in ["", "x", "yes", "abcde", "\u{53f0}"] {
        let expected = ("text".to_string(), format!("'{text}'"));
        assert_eq!(bound(inline(text)), expected, "inline {text:?}");
        let heap = JsValue::from_string_ptr(alloc_string(text).as_raw());
        assert!(heap.is_string());
        assert_eq!(bound(heap), expected, "heap {text:?}");
    }
}

#[test]
fn bigints_and_buffers_bind_their_value() {
    perry_ffi::initialize_runtime_fixture();
    for n in [
        "0",
        "5",
        "-1",
        "9223372036854775807",
        "-9223372036854775808",
    ] {
        let value = bigint_value(alloc_bigint_from_str(n));
        assert_eq!(
            parameter_value(value),
            Ok(SqliteValue::Integer(n.parse().unwrap()))
        );
    }
    let bytes = perry_ffi::bytes::from_slice(perry_ffi::bytes::Brand::Buffer, b"ab");
    assert_eq!(
        parameter_value(bytes),
        Ok(SqliteValue::Blob(b"ab".to_vec()))
    );
    assert_eq!(limbs_to_i64(&[1 << 63, 0]), None);
    assert_eq!(limbs_to_i64(&[u64::MAX, 0]), None);
    assert_eq!(limbs_to_i64(&[0, u64::MAX]), None);
}

fn array(values: &[JsValue]) -> *mut ArrayHeader {
    values.iter().fold(
        unsafe { perry_ffi::js_array_alloc(values.len() as u32) },
        |array, value| unsafe { perry_ffi::js_array_push(array, *value) },
    )
}

#[test]
fn the_number_of_values_must_match() {
    perry_ffi::initialize_runtime_fixture();
    let two = [None, None];
    let n = |n| JsValue::from_number(n);
    let read = |names: &[Option<String>], values: &[JsValue]| unsafe { bind(names, array(values)) };
    assert_eq!(
        read(&two, &[n(1.0), n(2.0)]),
        Ok(vec![SqliteValue::Real(1.0), SqliteValue::Real(2.0)])
    );
    let few = Err(Failure::Range(
        "Too few parameter values were provided".into(),
    ));
    assert_eq!(read(&two, &[n(1.0)]), few);
    assert_eq!(unsafe { bind(&two, std::ptr::null()) }, few);
    assert_eq!(
        read(&two, &[n(1.0), n(2.0), n(3.0)]),
        Err(Failure::Range(TOO_MANY.into()))
    );
    assert_eq!(
        read(&[Some("id".into())], &[]),
        Err(Failure::Type("Missing named parameters"))
    );
}

#[test]
fn a_boolean_is_refused() {
    assert!(matches!(
        parameter_value(JsValue::from_bool(true)),
        Err(Failure::Type(_))
    ));
}

#[test]
fn a_lone_surrogate_is_one_replacement_character() {
    assert_eq!(well_formed(b"a\xED\xA0\x80b"), "a\u{fffd}b");
    assert_eq!(well_formed(b"\xED\xA0\x80\xED\xB0\x80"), "\u{fffd}\u{fffd}");
    assert_eq!(
        well_formed("\u{1f600} \u{53f0}".as_bytes()),
        "\u{1f600} \u{53f0}"
    );
}
