//! #16347: `KeyObject.prototype.equals` on an asymmetric key. Asymmetric keys
//! are string-backed surrogates, so their `equals` is the string dispatch's
//! arm, not the secret key's buffer arm (#16342). Another asymmetric key
//! compares by its stored form and a secret key is `false`. A non-KeyObject
//! throws through `js_throw`, which the parity case
//! `crypto/key-object/asymmetric-equals.ts` covers end to end.

use crate::value::JSValue;

fn asymmetric_key(pem: &[u8], kind: u8) -> f64 {
    let s = crate::string::js_string_from_bytes(pem.as_ptr(), pem.len() as u32);
    crate::buffer::mark_as_asymmetric_key(s as usize, kind, 3);
    f64::from_bits(JSValue::string_ptr(s).bits())
}

fn equals(receiver: f64, other: f64) -> bool {
    let method = "equals";
    let args = [other];
    let result = unsafe {
        super::js_native_call_method(
            receiver,
            method.as_ptr() as *const i8,
            method.len(),
            args.as_ptr(),
            args.len(),
        )
    };
    let v = JSValue::from_bits(result.to_bits());
    assert!(v.is_bool(), "equals must answer a boolean");
    v.as_bool()
}

#[test]
fn an_asymmetric_key_compares_to_another_asymmetric_key() {
    let public = asymmetric_key(b"-----BEGIN PUBLIC KEY-----a", 1);
    assert!(equals(
        public,
        asymmetric_key(b"-----BEGIN PUBLIC KEY-----a", 1)
    ));
    assert!(!equals(
        public,
        asymmetric_key(b"-----BEGIN PUBLIC KEY-----b", 1)
    ));
    assert!(!equals(
        public,
        asymmetric_key(b"-----BEGIN PRIVATE KEY-----a", 2)
    ));
}

#[test]
fn an_asymmetric_key_is_not_equal_to_a_secret_key() {
    let public = asymmetric_key(b"-----BEGIN PUBLIC KEY-----", 1);
    let secret = crate::buffer::bytes::from_slice(
        crate::buffer::bytes::Brand::SecretKey,
        b"-----BEGIN PUBLIC KEY-----",
    );
    assert!(!equals(public, secret));
}
