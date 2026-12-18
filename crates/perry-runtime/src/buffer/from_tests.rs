use super::*;

#[test]
fn uint8array_of_an_inline_string_takes_its_number_as_length() {
    let length = |text: &[u8]| {
        let value = f64::from_bits(crate::value::JSValue::short_string_unchecked(text).bits());
        let view = js_uint8array_new(value);
        unsafe { super::super::store::length(view as usize) }
    };
    assert_eq!(length(b"2"), 2);
    assert_eq!(length(b" 3 "), 3);
    assert_eq!(length(b"x"), 0);
}
