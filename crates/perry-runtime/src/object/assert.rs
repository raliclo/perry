//! Node-compatible `assert` module runtime entry points.
//!
//! Split out of `object/mod.rs` (issue #1103). Pure relocation — no
//! logic changes.

use super::*;

fn undefined_f64() -> f64 {
    f64::from_bits(crate::value::JSValue::undefined().bits())
}

fn null_f64() -> f64 {
    f64::from_bits(crate::value::JSValue::null().bits())
}

fn string_f64(s: &str) -> f64 {
    let ptr = crate::string::js_string_from_bytes(s.as_ptr(), s.len() as u32);
    f64::from_bits(crate::value::JSValue::string_ptr(ptr).bits())
}

fn value_to_string(value: f64) -> String {
    unsafe {
        let ptr = crate::value::js_jsvalue_to_string(value);
        if ptr.is_null() {
            return String::new();
        }
        let len = (*ptr).byte_len as usize;
        let data = (ptr as *const u8).add(std::mem::size_of::<crate::StringHeader>());
        String::from_utf8_lossy(std::slice::from_raw_parts(data, len)).into_owned()
    }
}

fn string_header_to_string(ptr: *const crate::StringHeader) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe {
        let len = (*ptr).byte_len as usize;
        let data = (ptr as *const u8).add(std::mem::size_of::<crate::StringHeader>());
        String::from_utf8_lossy(std::slice::from_raw_parts(data, len)).into_owned()
    }
}

fn is_function_value(value: f64) -> bool {
    let ptr = crate::builtins::js_value_typeof(value) as *const crate::StringHeader;
    string_header_to_string(ptr) == "function"
}

fn is_string_value(value: f64) -> bool {
    crate::value::JSValue::from_bits(value.to_bits()).is_any_string()
}

/// `typeof value === "object" && value !== null`.
fn is_object_value(value: f64) -> bool {
    let ptr = crate::builtins::js_value_typeof(value) as *const crate::StringHeader;
    string_header_to_string(ptr) == "object" && !is_null_or_undefined(value)
}

fn is_null_or_undefined(value: f64) -> bool {
    let jv = crate::value::JSValue::from_bits(value.to_bits());
    jv.is_null() || jv.is_undefined()
}

fn gc_type_of(value: f64) -> Option<u8> {
    let jv = crate::value::JSValue::from_bits(value.to_bits());
    if !jv.is_pointer() {
        return None;
    }
    let ptr = jv.as_pointer::<u8>();
    if ptr.is_null() || (ptr as usize) < crate::gc::GC_HEADER_SIZE + 0x1000 {
        return None;
    }
    unsafe {
        let gc_header = ptr.sub(crate::gc::GC_HEADER_SIZE) as *const crate::gc::GcHeader;
        Some((*gc_header).obj_type)
    }
}

fn regexp_ptr(pattern: f64) -> Option<*const crate::regex::RegExpHeader> {
    let jv = crate::value::JSValue::from_bits(pattern.to_bits());
    if !jv.is_pointer() {
        return None;
    }
    let ptr = jv.as_pointer::<u8>();
    if !crate::regex::regexp_data_of(crate::value::js_nanbox_pointer((ptr) as i64)).is_some() {
        return None;
    }
    Some(ptr as *const crate::regex::RegExpHeader)
}

#[cfg(feature = "regex-engine")]
fn regex_test_value(pattern: f64, input: f64) -> Option<bool> {
    let re = regexp_ptr(pattern)?;
    let input_string = value_to_string(input);
    let input_ptr =
        crate::string::js_string_from_bytes(input_string.as_ptr(), input_string.len() as u32);
    Some(crate::regex::hooked::test(re, input_ptr) != 0)
}

/// Regex engine gated off: no RegExp value can exist, so `expected` is never a
/// RegExp — report "not a RegExp matcher" so callers fall to their non-regex
/// comparison path.
#[cfg(not(feature = "regex-engine"))]
fn regex_test_value(_pattern: f64, _input: f64) -> Option<bool> {
    None
}

#[cfg(feature = "regex-engine")]
fn regex_test_string(re: *const crate::regex::RegExpHeader, input: f64) -> bool {
    let input_ptr =
        crate::value::js_get_string_pointer_unified(input) as *const crate::StringHeader;
    !input_ptr.is_null() && crate::regex::hooked::test(re, input_ptr) != 0
}

#[cfg(not(feature = "regex-engine"))]
fn regex_test_string(_re: *const crate::regex::RegExpHeader, _input: f64) -> bool {
    false
}

fn validate_regexp_argument(regexp: f64) -> *const crate::regex::RegExpHeader {
    if let Some(re) = regexp_ptr(regexp) {
        return re;
    }
    let message = format!(
        "The \"regexp\" argument must be an instance of RegExp. Received {}",
        crate::fs::validate::describe_received(regexp)
    );
    crate::fs::validate::throw_type_error_with_code(&message, "ERR_INVALID_ARG_TYPE")
}

fn validate_assert_match_string(actual: f64, expected: f64, message: f64, operator: &str) {
    if crate::value::JSValue::from_bits(actual.to_bits()).is_any_string() {
        return;
    }
    let fallback = format!(
        "The \"string\" argument must be of type string. Received {}",
        crate::fs::validate::describe_received(actual)
    );
    throw_assertion(
        assertion_message(message, &fallback),
        actual,
        expected,
        operator,
        is_null_or_undefined(message),
    )
}

fn read_property(value: f64, key: &str) -> f64 {
    let jv = crate::value::JSValue::from_bits(value.to_bits());
    if !jv.is_pointer() {
        return undefined_f64();
    }
    let ptr = jv.as_pointer::<ObjectHeader>();
    if ptr.is_null() || (ptr as usize) < crate::gc::GC_HEADER_SIZE + 0x1000 {
        return undefined_f64();
    }
    let key_ptr = crate::string::js_string_from_bytes(key.as_ptr(), key.len() as u32);
    crate::object::js_object_get_field_by_name_f64(ptr, key_ptr)
}

/// `object[key]`, whatever kind of object it is; a getter runs, and may throw.
fn get_key(object: &crate::gc::RuntimeHandle<'_>, key: &crate::gc::RuntimeHandle<'_>) -> f64 {
    super::property_ops::reflect::js_reflect_get(
        object.get_nanbox_f64(),
        key.get_nanbox_f64(),
        object.get_nanbox_f64(),
    )
}

fn get_named(object: &crate::gc::RuntimeHandle<'_>, name: &str) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    get_key(object, &scope.root_nanbox_f64(string_f64(name)))
}

/// Node's `compareExceptionKey`: the key must be there, and be deep-strict
/// equal. A RegExp also matches a string property it tests true on.
fn validator_key_matches(
    actual: &crate::gc::RuntimeHandle<'_>,
    expected: &crate::gc::RuntimeHandle<'_>,
    key: f64,
) -> bool {
    let scope = crate::gc::RuntimeHandleScope::new();
    let key = scope.root_nanbox_f64(key);
    let found = scope.root_nanbox_f64(get_key(actual, &key));
    let wanted = scope.root_nanbox_f64(get_key(expected, &key));
    if is_string_value(found.get_nanbox_f64())
        && regex_test_value(wanted.get_nanbox_f64(), found.get_nanbox_f64()) == Some(true)
    {
        return true;
    }
    let present =
        crate::object::js_object_has_property(actual.get_nanbox_f64(), key.get_nanbox_f64());
    crate::value::js_is_truthy(present) != 0
        && deep_same_value(found.get_nanbox_f64(), wanted.get_nanbox_f64())
}

/// [`deep_equal_bool`], with 0 and -0 told apart as Node does.
fn deep_same_value(actual: f64, expected: f64) -> bool {
    let is_number = |value: f64| crate::value::JSValue::from_bits(value.to_bits()).is_number();
    if is_number(actual) && is_number(expected) {
        return assert_same_value(actual, expected);
    }
    deep_equal_bool(actual, expected)
}

/// An object validator: each of its own enumerable keys, and the `name` and
/// `message` of an Error, must match the thrown object's.
fn object_matcher_matches(
    actual: &crate::gc::RuntimeHandle<'_>,
    expected: &crate::gc::RuntimeHandle<'_>,
) -> bool {
    if !is_object_value(actual.get_nanbox_f64()) {
        return false;
    }
    let scope = crate::gc::RuntimeHandleScope::new();
    let keys = scope.root_raw_mut_ptr(crate::object::js_object_keys_value(
        expected.get_nanbox_f64(),
    ));
    let key_count = keys.with_const_ptr(crate::array::js_array_length);
    let is_error = crate::error::is_error_instance(expected.get_nanbox_f64());
    if key_count == 0 && !is_error {
        let message = format!(
            "The argument 'error' may not be an empty object. Received {}",
            inspected_value_to_string(expected.get_nanbox_f64())
        );
        crate::fs::validate::throw_type_error_with_code(&message, "ERR_INVALID_ARG_VALUE");
    }
    (0..key_count).all(|index| {
        let key = keys.with_const_ptr(|keys| crate::array::js_array_get_f64(keys, index));
        validator_key_matches(actual, expected, key)
    }) && (!is_error
        || ["name", "message"]
            .iter()
            .all(|name| validator_key_matches(actual, expected, string_f64(name))))
}

/// Is `Error` on the prototype chain of the function `constructor`
/// (`Object.prototype.isPrototypeOf.call(Error, constructor)`)?
fn extends_error(constructor: f64) -> bool {
    let scope = crate::gc::RuntimeHandleScope::new();
    let link = scope.root_nanbox_f64(constructor);
    loop {
        let parent = crate::object::js_object_get_prototype_of(link.get_nanbox_f64());
        if is_null_or_undefined(parent) {
            return false;
        }
        link.set_nanbox_f64(parent);
        let error = crate::object::builtin_constructor_value("Error");
        if link.get_nanbox_f64().to_bits() == error.to_bits() {
            return true;
        }
    }
}

/// A function matcher: a constructor the error is an instance of, or a
/// validation function that returns `true`. What the instance check or the
/// function throws is the caller's to see, never a mismatch.
fn function_matcher_matches(
    thrown: &crate::gc::RuntimeHandle<'_>,
    expected: &crate::gc::RuntimeHandle<'_>,
) -> bool {
    // An arrow function has no `prototype`, and `instanceof` would throw.
    let prototype = get_named(expected, "prototype");
    if !crate::value::JSValue::from_bits(prototype.to_bits()).is_undefined()
        && crate::value::js_is_truthy(crate::object::js_instanceof_dynamic(
            thrown.get_nanbox_f64(),
            expected.get_nanbox_f64(),
        )) != 0
    {
        return true;
    }
    if extends_error(expected.get_nanbox_f64()) {
        return false;
    }
    let receiver = crate::value::js_nanbox_pointer(js_object_alloc(0, 0) as i64);
    let args = [thrown.get_nanbox_f64()];
    let accepted = unsafe {
        crate::closure::js_native_call_value(
            expected.get_nanbox_f64(),
            crate::closure::JsThis::from_f64(receiver),
            args.as_ptr(),
            1,
        )
    };
    accepted.to_bits() == crate::value::TAG_TRUE
}

/// Node's `expectedException`: does `thrown` match the matcher `expected`?
fn expected_error_matches(thrown: f64, expected: f64) -> bool {
    let scope = crate::gc::RuntimeHandleScope::new();
    let thrown = scope.root_nanbox_f64(thrown);
    let expected = scope.root_nanbox_f64(expected);
    if is_function_value(expected.get_nanbox_f64()) {
        return function_matcher_matches(&thrown, &expected);
    }
    // A RegExp is tested against `String(thrown)` and nothing else:
    // `/^nope/` does not match `new Error("nope")`.
    regex_test_value(expected.get_nanbox_f64(), thrown.get_nanbox_f64())
        .unwrap_or_else(|| object_matcher_matches(&thrown, &expected))
}

fn invalid_matcher_argument(name: &str, instances: &str, value: f64) -> ! {
    let message = format!(
        "The \"{name}\" argument must be of type function or an instance of {instances}. Received {}",
        crate::fs::validate::describe_received(value)
    );
    crate::fs::validate::throw_type_error_with_code(&message, "ERR_INVALID_ARG_TYPE")
}

fn invalid_error_argument(value: f64) -> ! {
    invalid_matcher_argument("error", "Error, RegExp, or Object", value)
}

/// `: <message>` or `.`, the tail of the "Missing expected" and "Got unwanted"
/// messages.
fn message_tail(message: f64) -> String {
    if crate::value::js_is_truthy(message) != 0 {
        format!(": {}", value_to_string(message))
    } else {
        ".".to_string()
    }
}

/// A string second argument is the failure message. The thrown message in its
/// place means the caller expected it to be compared.
fn reject_ambiguous_message(thrown: &crate::gc::RuntimeHandle<'_>, text: f64) {
    let scope = crate::gc::RuntimeHandleScope::new();
    let text = scope.root_nanbox_f64(text);
    let is_object = is_object_value(thrown.get_nanbox_f64());
    let thrown_text = if is_object {
        get_named(thrown, "message")
    } else {
        thrown.get_nanbox_f64()
    };
    if assert_same_value(thrown_text, text.get_nanbox_f64()) {
        let message = format!(
            "The \"error/message\" argument is ambiguous. The error {}\"{}\" is identical to the message.",
            if is_object { "message " } else { "" },
            value_to_string(text.get_nanbox_f64())
        );
        crate::fs::validate::throw_type_error_with_code(&message, "ERR_AMBIGUOUS_ARGUMENT");
    }
}

/// Node's `expectsError`, the check of `throws` and `rejects` on what was
/// thrown (`None`: nothing). It returns when the assertion holds.
fn expects_error(thrown: Option<f64>, expected: f64, message: f64, operator: &str) {
    let scope = crate::gc::RuntimeHandleScope::new();
    let threw = thrown.is_some();
    let thrown = scope.root_nanbox_f64(thrown.unwrap_or_else(undefined_f64));
    let mut expected = scope.root_nanbox_f64(expected);
    let mut message = scope.root_nanbox_f64(message);
    if is_string_value(expected.get_nanbox_f64()) {
        if !crate::value::JSValue::from_bits(message.get_nanbox_u64()).is_undefined() {
            invalid_error_argument(expected.get_nanbox_f64());
        }
        if threw {
            reject_ambiguous_message(&thrown, expected.get_nanbox_f64());
        }
        message = expected;
        expected = scope.root_nanbox_f64(undefined_f64());
    } else if !is_null_or_undefined(expected.get_nanbox_f64())
        && !is_object_value(expected.get_nanbox_f64())
        && !is_function_value(expected.get_nanbox_f64())
    {
        invalid_error_argument(expected.get_nanbox_f64());
    }
    let has_matcher = !is_null_or_undefined(expected.get_nanbox_f64());
    if !threw {
        let kind = if operator == "rejects" {
            "rejection"
        } else {
            "exception"
        };
        let mut text = format!("Missing expected {kind}");
        if has_matcher {
            let name = get_named(&expected, "name");
            if crate::value::js_is_truthy(name) != 0 {
                text.push_str(&format!(" ({})", value_to_string(name)));
            }
        }
        text.push_str(&message_tail(message.get_nanbox_f64()));
        throw_assertion(
            text,
            undefined_f64(),
            expected.get_nanbox_f64(),
            operator,
            false,
        );
    }
    if has_matcher && !expected_error_matches(thrown.get_nanbox_f64(), expected.get_nanbox_f64()) {
        let fallback = if operator == "rejects" {
            "The rejection did not match the expected matcher"
        } else {
            "The thrown error did not match the expected matcher"
        };
        let text = assertion_message(message.get_nanbox_f64(), fallback);
        throw_assertion(
            text,
            thrown.get_nanbox_f64(),
            expected.get_nanbox_f64(),
            operator,
            is_null_or_undefined(message.get_nanbox_f64()),
        );
    }
}

/// Node's `expectsNoError`, the check of `doesNotThrow` and `doesNotReject` on
/// a thrown value. It returns when the matcher does not match, and the caller
/// throws the value on.
fn expects_no_error(thrown: f64, expected: f64, message: f64, operator: &str) {
    let scope = crate::gc::RuntimeHandleScope::new();
    let thrown = scope.root_nanbox_f64(thrown);
    let mut expected = scope.root_nanbox_f64(expected);
    let mut message = scope.root_nanbox_f64(message);
    if is_string_value(expected.get_nanbox_f64()) {
        message = expected;
        expected = scope.root_nanbox_f64(undefined_f64());
    }
    if crate::value::js_is_truthy(expected.get_nanbox_f64()) != 0 {
        if !is_function_value(expected.get_nanbox_f64())
            && regexp_ptr(expected.get_nanbox_f64()).is_none()
        {
            invalid_matcher_argument("expected", "RegExp", expected.get_nanbox_f64());
        }
        if !expected_error_matches(thrown.get_nanbox_f64(), expected.get_nanbox_f64()) {
            return;
        }
    }
    let kind = if operator == "doesNotReject" {
        "rejection"
    } else {
        "exception"
    };
    let tail = message_tail(message.get_nanbox_f64());
    let value = thrown.get_nanbox_f64();
    let actual_message = if is_object_value(value) || is_function_value(value) {
        get_named(&thrown, "message")
    } else {
        undefined_f64()
    };
    let text = format!(
        "Got unwanted {kind}{tail}\nActual message: \"{}\"",
        value_to_string(actual_message)
    );
    throw_assertion(
        text,
        thrown.get_nanbox_f64(),
        expected.get_nanbox_f64(),
        operator,
        false,
    )
}

fn call_block_capturing_throw(block: f64) -> Result<f64, crate::exception::Caught> {
    crate::exception::catch_thrown(|| unsafe {
        crate::closure::js_native_call_value(
            block,
            crate::closure::plain_call_receiver(),
            std::ptr::null(),
            0,
        )
    })
}

fn invalid_function_argument(arg_name: &str, value: f64) -> ! {
    let message = format!(
        "The \"{arg_name}\" argument must be of type function. Received {}",
        crate::fs::validate::describe_received(value)
    );
    crate::fs::validate::throw_type_error_with_code(&message, "ERR_INVALID_ARG_TYPE")
}

fn invalid_promise_fn_argument(value: f64) -> f64 {
    let message = format!(
        "The \"promiseFn\" argument must be of type function or an instance of Promise. Received {}",
        crate::fs::validate::describe_received(value)
    );
    crate::fs::validate::build_type_error_with_code_value(&message, "ERR_INVALID_ARG_TYPE")
}

fn invalid_promise_fn_return(value: f64) -> f64 {
    let message = format!(
        "Expected instance of Promise to be returned from the \"promiseFn\" function but got {}.",
        crate::fs::validate::describe_received(value)
    );
    crate::fs::validate::build_type_error_with_code_value(&message, "ERR_INVALID_RETURN_VALUE")
}

fn assertion_message(custom_message: f64, fallback: &str) -> String {
    if is_null_or_undefined(custom_message) {
        fallback.to_string()
    } else {
        value_to_string(custom_message)
    }
}

fn make_assertion_error(
    message: String,
    actual: f64,
    expected: f64,
    operator: &str,
    generated: bool,
) -> f64 {
    assertion_error_on(None, message, actual, expected, operator, generated)
}

/// The AssertionError fields on `receiver` (`super(options)` of a class
/// extending AssertionError: the derived `new` already made `this`, with the
/// subclass prototype), or on a fresh object born linked to
/// `AssertionError.prototype`.
fn assertion_error_on(
    receiver: Option<*mut ObjectHeader>,
    message: String,
    actual: f64,
    expected: f64,
    operator: &str,
    generated: bool,
) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    let actual = scope.root_nanbox_f64(actual);
    let expected = scope.root_nanbox_f64(expected);
    let receiver = receiver.map(|receiver| scope.root_raw_mut_ptr(receiver));
    // node: `class AssertionError extends Error`. The instance is born linked
    // to `assert.AssertionError.prototype`, whose [[Prototype]] is
    // `Error.prototype`: the chain answers `instanceof` and `constructor`.
    let obj = if let Some(receiver) = receiver {
        receiver
    } else {
        let prototype = {
            let constructor =
                scope.root_nanbox_f64(super::native_module::assert_assertion_error_export(0));
            let ptr = crate::value::js_nanbox_get_pointer(constructor.get_nanbox_f64()) as usize;
            scope.root_nanbox_f64(if ptr == 0 {
                undefined_f64()
            } else {
                crate::closure::closure_get_dynamic_prop(ptr, "prototype")
            })
        };
        let obj = scope.root_raw_mut_ptr(js_object_alloc(0, 8));
        if crate::value::JSValue::from_bits(prototype.get_nanbox_u64()).is_pointer() {
            obj.with_mut_ptr::<ObjectHeader, _>(|obj_ptr| {
                super::prototype_chain::object_link_class_default_prototype(
                    obj_ptr as usize,
                    prototype.get_nanbox_u64(),
                )
            });
        }
        obj
    };
    // node's own keys, in its order: `message` and `name` are not enumerable.
    let define = |key: &str, value: f64, enumerable: bool| {
        let value = scope.root_nanbox_f64(value);
        let key_ptr = crate::string::js_string_from_bytes(key.as_ptr(), key.len() as u32);
        obj.with_mut_ptr::<ObjectHeader, _>(|obj_ptr| {
            super::define_builtin_data_property(
                obj_ptr,
                key_ptr,
                value.get_nanbox_f64(),
                key.to_string(),
                super::PropertyAttrs::new(true, enumerable, true),
            )
        });
    };
    define("message", string_f64(&message), false);
    define(
        "generatedMessage",
        f64::from_bits(crate::value::JSValue::bool(generated).bits()),
        true,
    );
    define("name", string_f64("AssertionError"), false);
    define("code", string_f64("ERR_ASSERTION"), true);
    define("actual", actual.get_nanbox_f64(), true);
    define("expected", expected.get_nanbox_f64(), true);
    // An absent operator surfaces as `undefined` (matching Node), not an
    // empty string. The assert.* helpers always pass a non-empty operator,
    // so this only affects `new AssertionError({ ... })` with no operator.
    define(
        "operator",
        if operator.is_empty() {
            undefined_f64()
        } else {
            string_f64(operator)
        },
        true,
    );
    define("diff", string_f64("simple"), true);
    obj.with_mut_ptr::<ObjectHeader, _>(|obj_ptr| crate::value::js_nanbox_pointer(obj_ptr as i64))
}

/// `AssertionError.prototype.toString`: `${name} [${code}]: ${message}`, read
/// from the receiver like node's own method.
pub(crate) extern "C" fn js_assert_assertion_error_to_string(
    _closure: *const crate::closure::ClosureHeader,
    this: crate::closure::JsThis,
) -> f64 {
    let receiver = this.as_f64();
    let scope = crate::gc::RuntimeHandleScope::new();
    let receiver = scope.root_nanbox_f64(receiver);
    let read = |key: &str| -> String {
        let value = unsafe {
            crate::value::js_dynamic_object_get_property(
                receiver.get_nanbox_f64(),
                key.as_ptr().cast(),
                key.len(),
            )
        };
        value_to_string(value)
    };
    let name = read("name");
    let code = read("code");
    let message = read("message");
    string_f64(&format!("{name} [{code}]: {message}"))
}

/// `new <assert constructor export>(...)` reached through the export's value
/// (`new ns.AssertionError(o)`, `const { Assert } = require("assert")`).
/// `None` for an export that is no constructor of this module.
pub(crate) unsafe fn assert_export_construct(
    property: &str,
    args: *const f64,
    len: usize,
) -> Option<f64> {
    let options = if len == 0 || args.is_null() {
        undefined_f64()
    } else {
        *args
    };
    match property {
        "AssertionError" => Some(js_assert_assertion_error_ctor(options)),
        "Assert" => Some(js_assert_assert_ctor(options)),
        _ => None,
    }
}

fn throw_assertion(
    message: String,
    actual: f64,
    expected: f64,
    operator: &str,
    generated: bool,
) -> ! {
    // An AssertionError is built outside the error constructors and carries
    // program values (`actual`, `expected`): open.
    crate::exception::throw_open(make_assertion_error(
        message, actual, expected, operator, generated,
    ))
}

fn if_error_value_message(value: f64) -> Option<String> {
    match gc_type_of(value) {
        Some(
            crate::gc_object_type_pat!() | crate::gc_array_type_pat!() | crate::gc::GC_TYPE_ERROR,
        ) => {}
        _ => return None,
    }

    let message = read_property(value, "message");
    if !crate::value::JSValue::from_bits(message.to_bits()).is_any_string() {
        return None;
    }

    let message = value_to_string(message);
    if !message.is_empty() {
        return Some(message);
    }

    let name = read_property(value, "name");
    if crate::value::JSValue::from_bits(name.to_bits()).is_any_string() {
        let name = value_to_string(name);
        if !name.is_empty() {
            return Some(name);
        }
    }

    Some(message)
}

fn inspected_value_to_string(value: f64) -> String {
    let inspected = crate::builtins::js_util_inspect(value, undefined_f64());
    value_to_string(inspected)
}

fn if_error_message(value: f64) -> String {
    let value_message =
        if_error_value_message(value).unwrap_or_else(|| inspected_value_to_string(value));
    format!("ifError got unwanted exception: {value_message}")
}

fn promise_ptr_from_value(value: f64) -> Option<*mut crate::promise::Promise> {
    if crate::promise::js_value_is_promise(value) == 0 {
        return None;
    }
    let ptr = crate::value::js_nanbox_get_pointer(value) as *mut crate::promise::Promise;
    (!ptr.is_null()).then_some(ptr)
}

fn promise_value_from_ptr(promise: *mut crate::promise::Promise) -> f64 {
    f64::from_bits(crate::value::JSValue::pointer(promise as *const u8).bits())
}

fn rejected_promise(reason: f64) -> *mut crate::promise::Promise {
    let promise = crate::promise::js_promise_new();
    crate::promise::js_promise_reject(promise, reason);
    promise
}

struct AssertAsyncInput {
    promise: *mut crate::promise::Promise,
    validation_error: bool,
}

fn promise_from_assert_async_input(input: f64) -> AssertAsyncInput {
    if let Some(promise) = promise_ptr_from_value(input) {
        return AssertAsyncInput {
            promise,
            validation_error: false,
        };
    }
    if !is_function_value(input) {
        return AssertAsyncInput {
            promise: rejected_promise(invalid_promise_fn_argument(input)),
            validation_error: true,
        };
    }
    let (promise, validation_error) = match call_block_capturing_throw(input) {
        Ok(value) => match promise_ptr_from_value(value) {
            Some(promise) => (promise, false),
            None => (rejected_promise(invalid_promise_fn_return(value)), true),
        },
        // Thrown before there was a promise: not a rejection to match.
        Err(reason) => (rejected_promise(reason.value()), true),
    };
    AssertAsyncInput {
        promise,
        validation_error,
    }
}

/// Run `check` and settle the promise the assertion returned: whatever it
/// throws, a getter's or a validator's error included, rejects that promise.
/// `Ok(false)` rejects it with `reason`.
fn settle_assertion(
    closure: *const crate::closure::ClosureHeader,
    reason: f64,
    check: impl FnOnce() -> bool,
) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    let result = scope.root_raw_mut_ptr(
        crate::closure::closure_capture_ref(closure, 0) as *mut crate::promise::Promise
    );
    let reason = scope.root_nanbox_f64(reason);
    let outcome = crate::exception::catch_js_throw(check);
    result.with_mut_ptr(|result| match outcome {
        Ok(true) => crate::promise::js_promise_resolve(result, undefined_f64()),
        Ok(false) => crate::promise::js_promise_reject(result, reason.get_nanbox_f64()),
        Err(error) => crate::promise::js_promise_reject(result, error),
    });
    undefined_f64()
}

extern "C" fn assert_rejects_fulfilled(
    closure: *const crate::closure::ClosureHeader,
    _this: crate::closure::JsThis,
    _value: f64,
) -> f64 {
    let expected = crate::closure::js_closure_get_capture_f64(closure, 1);
    let message = crate::closure::js_closure_get_capture_f64(closure, 2);
    settle_assertion(closure, undefined_f64(), || {
        expects_error(None, expected, message, "rejects");
        true
    })
}

extern "C" fn assert_rejects_rejected(
    closure: *const crate::closure::ClosureHeader,
    _this: crate::closure::JsThis,
    reason: f64,
) -> f64 {
    let expected = crate::closure::js_closure_get_capture_f64(closure, 1);
    let message = crate::closure::js_closure_get_capture_f64(closure, 2);
    settle_assertion(closure, reason, || {
        expects_error(Some(reason), expected, message, "rejects");
        true
    })
}

extern "C" fn assert_does_not_reject_fulfilled(
    closure: *const crate::closure::ClosureHeader,
    _this: crate::closure::JsThis,
    _value: f64,
) -> f64 {
    let result = crate::closure::closure_capture_ref(closure, 0) as *mut crate::promise::Promise;
    crate::promise::js_promise_resolve(result, undefined_f64());
    undefined_f64()
}

extern "C" fn assert_does_not_reject_rejected(
    closure: *const crate::closure::ClosureHeader,
    _this: crate::closure::JsThis,
    reason: f64,
) -> f64 {
    let expected = crate::closure::js_closure_get_capture_f64(closure, 1);
    let message = crate::closure::js_closure_get_capture_f64(closure, 2);
    // A rejection the matcher does not match is passed on unchanged.
    settle_assertion(closure, reason, || {
        expects_no_error(reason, expected, message, "doesNotReject");
        false
    })
}

fn closure3(
    func: *const crate::closure::JsFunctionInfo,
    result: *mut crate::promise::Promise,
    expected: f64,
    message: f64,
) -> *const crate::closure::ClosureHeader {
    let closure = crate::closure::js_closure_alloc(func, 3);
    crate::closure::closure_set_capture_ref(closure, 0, result as i64);
    crate::closure::js_closure_set_capture_f64(closure, 1, expected);
    crate::closure::js_closure_set_capture_f64(closure, 2, message);
    closure
}

fn deep_equal_bool(actual: f64, expected: f64) -> bool {
    crate::value::js_is_truthy(crate::builtins::js_util_is_deep_strict_equal(
        actual, expected,
    )) != 0
}

fn deep_equal_skip_prototype_bool(actual: f64, expected: f64) -> bool {
    crate::value::js_is_truthy(
        crate::builtins::js_util_is_deep_strict_equal_skip_prototype(actual, expected),
    ) != 0
}

pub(crate) fn heap_value_type(value: f64) -> Option<(*const u8, u8)> {
    let jv = crate::value::JSValue::from_bits(value.to_bits());
    if !jv.is_pointer() {
        return None;
    }
    let ptr = jv.as_pointer::<u8>();
    if ptr.is_null() || (ptr as usize) < crate::gc::GC_HEADER_SIZE + 0x1000 {
        return None;
    }
    unsafe {
        let gc_header = ptr.sub(crate::gc::GC_HEADER_SIZE) as *const crate::gc::GcHeader;
        Some((ptr, (*gc_header).obj_type))
    }
}

fn partial_array_equal(
    actual: &crate::gc::RuntimeHandle<'_>,
    expected: &crate::gc::RuntimeHandle<'_>,
) -> bool {
    let actual = || crate::builtins::rooted_array(actual);
    let expected = || crate::builtins::rooted_array(expected);
    if crate::array::js_array_length(expected()) > crate::array::js_array_length(actual()) {
        return false;
    }

    let scope = crate::gc::RuntimeHandleScope::new();
    let keys = crate::object::js_object_keys(expected() as *const ObjectHeader);
    let keys = scope.root_raw_const_ptr(keys);
    let key_count = keys.with_const_ptr(|keys| crate::array::js_array_length(keys));
    for key_index in 0..key_count {
        let key = keys.with_const_ptr(|keys| crate::array::js_array_get_f64(keys, key_index));
        let Some(element_index) = array_index_key(key) else {
            return false;
        };
        if !array_has_index(actual(), element_index) {
            return false;
        }
        let actual_value = crate::array::js_array_get_f64(actual(), element_index);
        let expected_value = crate::array::js_array_get_f64(expected(), element_index);
        if !partial_deep_equal_bool(actual_value, expected_value) {
            return false;
        }
    }
    true
}

fn array_has_index(arr: *const crate::array::ArrayHeader, index: u32) -> bool {
    if arr.is_null() || index >= crate::array::js_array_length(arr) {
        return false;
    }
    unsafe {
        let elements =
            crate::array::array_elements_ptr(arr as *const crate::array::ArrayHeader) as *const u64;
        std::ptr::read(elements.add(index as usize)) != crate::value::TAG_HOLE
    }
}

fn array_index_key(key_value: f64) -> Option<u32> {
    let key = crate::JSValue::from_bits(key_value.to_bits());
    let mut sso_buf = [0u8; crate::value::SHORT_STRING_MAX_LEN];
    let bytes = unsafe { crate::string::js_string_key_bytes(key, &mut sso_buf)? };
    if bytes.is_empty() {
        return None;
    }
    let mut index = 0u32;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return None;
        }
        index = index.checked_mul(10)?;
        index = index.checked_add((byte - b'0') as u32)?;
    }
    Some(index)
}

fn partial_object_equal(
    actual: &crate::gc::RuntimeHandle<'_>,
    expected: &crate::gc::RuntimeHandle<'_>,
) -> bool {
    let scope = crate::gc::RuntimeHandleScope::new();
    let keys = crate::object::js_object_keys_value(expected.get_nanbox_f64());
    let keys = scope.root_raw_const_ptr(keys);
    let key_count = keys.with_const_ptr(|keys| crate::array::js_array_length(keys));
    for index in 0..key_count {
        let key = || keys.with_const_ptr(|keys| crate::array::js_array_get_f64(keys, index));
        let owned = crate::object::js_object_has_own(actual.get_nanbox_f64(), key());
        if crate::value::js_is_truthy(owned) == 0 {
            return false;
        }
        let scope = crate::gc::RuntimeHandleScope::new();
        let actual_prop = crate::value::js_dyn_index_get(actual.get_nanbox_f64(), key());
        let actual_prop = scope.root_nanbox_f64(actual_prop);
        let expected_prop = crate::value::js_dyn_index_get(expected.get_nanbox_f64(), key());
        if !partial_deep_equal_bool(actual_prop.get_nanbox_f64(), expected_prop) {
            return false;
        }
    }
    true
}

/// The comparisons and property reads here can run a getter that collects, so
/// both operands are read through roots.
fn partial_deep_equal_bool(actual: f64, expected: f64) -> bool {
    let scope = crate::gc::RuntimeHandleScope::new();
    let actual = scope.root_nanbox_f64(actual);
    let expected = scope.root_nanbox_f64(expected);
    if deep_equal_bool(actual.get_nanbox_f64(), expected.get_nanbox_f64()) {
        return true;
    }
    let Some((_, actual_type)) = heap_value_type(actual.get_nanbox_f64()) else {
        return false;
    };
    let Some((_, expected_type)) = heap_value_type(expected.get_nanbox_f64()) else {
        return false;
    };
    if actual_type != expected_type {
        return false;
    }
    match expected_type {
        crate::gc_array_type_pat!() => partial_array_equal(&actual, &expected),
        crate::gc_object_type_pat!() => partial_object_equal(&actual, &expected),
        _ => false,
    }
}

fn assert_same_value(actual: f64, expected: f64) -> bool {
    #[inline(always)]
    fn numeric_value(raw: f64) -> Option<f64> {
        let bits = raw.to_bits();
        let value = crate::value::JSValue::from_bits(bits);
        // Plain IEEE-754 values, including the canonical raw NaN bucket
        // (0x7FF8) and all negative numbers, are numbers. Perry tagged
        // values use 0x7FF9..=0x7FFF, so do not classify them as NaN just
        // because f64::is_nan observes their NaN-box encoding.
        if value.is_number() {
            Some(raw)
        } else {
            None
        }
    }

    // Node assert.strictEqual follows SameValue semantics: NaN equals NaN,
    // but +0 and -0 are different.
    if let (Some(actual_num), Some(expected_num)) = (numeric_value(actual), numeric_value(expected))
    {
        if actual_num.is_nan() && expected_num.is_nan() {
            return true;
        }
        if actual_num == 0.0 && expected_num == 0.0 {
            return actual_num.to_bits() == expected_num.to_bits();
        }
        return actual_num == expected_num;
    }

    crate::value::js_jsvalue_equals(actual, expected) != 0
}

crate::fn_info!(#[realm(throws = passes(1))] declare
#[unsafe(no_mangle)]
pub extern "C" fn js_assert_ok(value: f64, message: f64) -> f64 {
    if crate::value::js_is_truthy(value) != 0 {
        return undefined_f64();
    }
    if crate::error::is_error_like(message) {
        // The program's own error passed as the message is thrown as is.
        crate::exception::throw_program_value(message);
    }
    throw_assertion(
        assertion_message(message, "The expression evaluated to a falsy value"),
        value,
        f64::from_bits(crate::value::JSValue::bool(true).bits()),
        "==",
        is_null_or_undefined(message),
    )
}
);

crate::fn_info!(#[realm(throws = passes(0))] declare
#[unsafe(no_mangle)]
pub extern "C" fn js_assert_fail(message: f64) -> f64 {
    if crate::error::is_error_like(message) {
        // The program's own error passed as the message is thrown as is.
        crate::exception::throw_program_value(message);
    }
    throw_assertion(
        assertion_message(message, "Failed"),
        undefined_f64(),
        undefined_f64(),
        "fail",
        is_null_or_undefined(message),
    )
}
);

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_strict_equal(actual: f64, expected: f64, message: f64) -> f64 {
    if assert_same_value(actual, expected) {
        return undefined_f64();
    }
    throw_assertion(
        assertion_message(message, "Expected values to be strictly equal:"),
        actual,
        expected,
        "strictEqual",
        is_null_or_undefined(message),
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_not_strict_equal(actual: f64, expected: f64, message: f64) -> f64 {
    if !assert_same_value(actual, expected) {
        return undefined_f64();
    }
    throw_assertion(
        assertion_message(
            message,
            "Expected actual to be strictly unequal to expected",
        ),
        actual,
        expected,
        "notStrictEqual",
        is_null_or_undefined(message),
    )
}

/// Audit #18: `node:assert` loose equality (`assert.equal` / `assert.notEqual`)
/// must use the SAME abstract equality as the `==` operator — `js_loose_eq`,
/// which performs full ToPrimitive coercion and BigInt==Number comparison. The
/// previously-used `js_jsvalue_loose_equals` is a drifted variant lacking both,
/// so `assert.equal(1n, 1)` wrongly threw (`1n == 1` is true) and
/// `assert.equal(new Number(1), 1)` etc. disagreed with `==`. (`assert.deepEqual`
/// leaf coercion is a separate, deeper path — not changed here.)
fn assert_loose_eq(actual: f64, expected: f64) -> bool {
    crate::builtins::js_loose_eq(
        crate::value::JSValue::from_bits(actual.to_bits()),
        crate::value::JSValue::from_bits(expected.to_bits()),
    )
    .as_bool()
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_equal(actual: f64, expected: f64, message: f64) -> f64 {
    if assert_loose_eq(actual, expected) {
        return undefined_f64();
    }
    throw_assertion(
        assertion_message(message, "Expected values to be loosely equal"),
        actual,
        expected,
        "==",
        is_null_or_undefined(message),
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_not_equal(actual: f64, expected: f64, message: f64) -> f64 {
    if !assert_loose_eq(actual, expected) {
        return undefined_f64();
    }
    throw_assertion(
        assertion_message(message, "Expected values to be loosely unequal"),
        actual,
        expected,
        "!=",
        is_null_or_undefined(message),
    )
}

/// Throw the AssertionError of `operator` unless `equal(actual, expected)` is
/// `wanted`. The comparison can run a getter that moves its operands.
fn assert_comparison(
    equal: fn(f64, f64) -> bool,
    wanted: bool,
    [actual, expected, message]: [f64; 3],
    fallback: &str,
    operator: &str,
) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    let actual = scope.root_nanbox_f64(actual);
    let expected = scope.root_nanbox_f64(expected);
    let message = scope.root_nanbox_f64(message);
    if equal(actual.get_nanbox_f64(), expected.get_nanbox_f64()) == wanted {
        return undefined_f64();
    }
    let text = assertion_message(message.get_nanbox_f64(), fallback);
    throw_assertion(
        text,
        actual.get_nanbox_f64(),
        expected.get_nanbox_f64(),
        operator,
        is_null_or_undefined(message.get_nanbox_f64()),
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_deep_strict_equal(actual: f64, expected: f64, message: f64) -> f64 {
    assert_comparison(
        deep_equal_bool,
        true,
        [actual, expected, message],
        "Expected values to be deeply strictly equal",
        "deepStrictEqual",
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_deep_strict_equal_skip_prototype(
    actual: f64,
    expected: f64,
    message: f64,
) -> f64 {
    assert_comparison(
        deep_equal_skip_prototype_bool,
        true,
        [actual, expected, message],
        "Expected values to be deeply strictly equal",
        "deepStrictEqual",
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_partial_deep_strict_equal(
    actual: f64,
    expected: f64,
    message: f64,
) -> f64 {
    assert_comparison(
        partial_deep_equal_bool,
        true,
        [actual, expected, message],
        "Expected values to be partially deeply strictly equal",
        "partialDeepStrictEqual",
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_deep_equal(actual: f64, expected: f64, message: f64) -> f64 {
    assert_comparison(
        deep_equal_bool,
        true,
        [actual, expected, message],
        "Expected values to be deeply equal",
        "deepEqual",
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_deep_equal_skip_prototype(
    actual: f64,
    expected: f64,
    message: f64,
) -> f64 {
    assert_comparison(
        deep_equal_skip_prototype_bool,
        true,
        [actual, expected, message],
        "Expected values to be deeply equal",
        "deepEqual",
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_not_deep_strict_equal(actual: f64, expected: f64, message: f64) -> f64 {
    assert_comparison(
        deep_equal_bool,
        false,
        [actual, expected, message],
        "Expected actual not to be deeply strictly equal to expected",
        "notDeepStrictEqual",
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_not_deep_strict_equal_skip_prototype(
    actual: f64,
    expected: f64,
    message: f64,
) -> f64 {
    assert_comparison(
        deep_equal_skip_prototype_bool,
        false,
        [actual, expected, message],
        "Expected actual not to be deeply strictly equal to expected",
        "notDeepStrictEqual",
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_not_deep_equal(actual: f64, expected: f64, message: f64) -> f64 {
    assert_comparison(
        deep_equal_bool,
        false,
        [actual, expected, message],
        "Expected actual not to be deeply equal to expected",
        "notDeepEqual",
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_not_deep_equal_skip_prototype(
    actual: f64,
    expected: f64,
    message: f64,
) -> f64 {
    assert_comparison(
        deep_equal_skip_prototype_bool,
        false,
        [actual, expected, message],
        "Expected actual not to be deeply equal to expected",
        "notDeepEqual",
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_match(actual: f64, expected: f64, message: f64) -> f64 {
    let re = validate_regexp_argument(expected);
    validate_assert_match_string(actual, expected, message, "match");
    if regex_test_string(re, actual) {
        return undefined_f64();
    }
    throw_assertion(
        assertion_message(message, "The input did not match the regular expression"),
        actual,
        expected,
        "match",
        is_null_or_undefined(message),
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_does_not_match(actual: f64, expected: f64, message: f64) -> f64 {
    let re = validate_regexp_argument(expected);
    validate_assert_match_string(actual, expected, message, "doesNotMatch");
    if !regex_test_string(re, actual) {
        return undefined_f64();
    }
    throw_assertion(
        assertion_message(
            message,
            "The input was expected to not match the regular expression",
        ),
        actual,
        expected,
        "doesNotMatch",
        is_null_or_undefined(message),
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_throws(block: f64, expected: f64, message: f64) -> f64 {
    if !is_function_value(block) {
        invalid_function_argument("fn", block);
    }
    let scope = crate::gc::RuntimeHandleScope::new();
    let expected = scope.root_nanbox_f64(expected);
    let message = scope.root_nanbox_f64(message);
    let thrown = call_block_capturing_throw(block).err();
    expects_error(
        thrown.map(|thrown| thrown.value()),
        expected.get_nanbox_f64(),
        message.get_nanbox_f64(),
        "throws",
    );
    undefined_f64()
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_does_not_throw(block: f64, expected: f64, message: f64) -> f64 {
    if !is_function_value(block) {
        invalid_function_argument("fn", block);
    }
    let scope = crate::gc::RuntimeHandleScope::new();
    let expected = scope.root_nanbox_f64(expected);
    let message = scope.root_nanbox_f64(message);
    if let Err(thrown) = call_block_capturing_throw(block) {
        let thrown = thrown.root(&scope);
        expects_no_error(
            thrown.value(),
            expected.get_nanbox_f64(),
            message.get_nanbox_f64(),
            "doesNotThrow",
        );
        // A throw the matcher does not match is passed on unchanged.
        crate::exception::rethrow_caught(thrown.caught());
    }
    undefined_f64()
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_rejects(input: f64, expected: f64, message: f64) -> f64 {
    let source = promise_from_assert_async_input(input);
    if source.validation_error {
        return promise_value_from_ptr(source.promise);
    }
    let result = crate::promise::js_promise_new();
    let on_fulfilled = closure3(
        crate::fn_info!(assert_rejects_fulfilled, 1),
        result,
        expected,
        message,
    );
    let on_rejected = closure3(
        crate::fn_info!(assert_rejects_rejected, 1),
        result,
        expected,
        message,
    );
    crate::promise::js_promise_then(source.promise, on_fulfilled, on_rejected);
    promise_value_from_ptr(result)
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_does_not_reject(input: f64, expected: f64, message: f64) -> f64 {
    let source = promise_from_assert_async_input(input);
    if source.validation_error {
        return promise_value_from_ptr(source.promise);
    }
    let result = crate::promise::js_promise_new();
    let on_fulfilled =
        crate::closure::js_closure_alloc(crate::fn_info!(assert_does_not_reject_fulfilled, 1), 1);
    crate::closure::closure_set_capture_ref(on_fulfilled, 0, result as i64);
    let on_rejected = closure3(
        crate::fn_info!(assert_does_not_reject_rejected, 1),
        result,
        expected,
        message,
    );
    crate::promise::js_promise_then(source.promise, on_fulfilled, on_rejected);
    promise_value_from_ptr(result)
}

/// `new assert.AssertionError({actual, expected, operator, message, ...})`
/// constructor. Reuses `make_assertion_error` so the resulting object is
/// linked to `assert.AssertionError.prototype` (and through it to
/// `Error.prototype`) and has the standard `actual` / `expected` /
/// `operator` / `code` / `message` / `generatedMessage` fields Node
/// attaches.
///
/// #3034 — Node requires an options object: a missing/null/primitive
/// `options` throws `TypeError [ERR_INVALID_ARG_TYPE]`. When `message` is
/// absent, Node generates a default from `actual`/`operator`/`expected`. We
/// emit the generic comparison summary `"<actual> <operator> <expected>"`
/// (the format Node uses for non-diffing operators like `===`, and the one
/// the issue's surface exercises); the elaborate per-operator diff messages
/// for `strictEqual`/`deepStrictEqual`/… are produced by the assert.* helpers
/// themselves, not by this direct-construction path.
#[unsafe(no_mangle)]
pub extern "C" fn js_assert_assertion_error_ctor(options: f64) -> f64 {
    assertion_error_from_options(None, options)
}

/// `super(options)` in a class extending `AssertionError`: initialize the
/// derived receiver, which keeps its own (subclass) prototype.
pub(crate) fn js_assert_assertion_error_init_receiver(receiver: f64, options: f64) -> f64 {
    let jv = crate::value::JSValue::from_bits(receiver.to_bits());
    let receiver = if jv.is_pointer()
        // SAFETY: a POINTER-tagged value; the probe validates the header.
        && unsafe { crate::value::addr_class::try_read_gc_header(jv.as_pointer::<u8>() as usize) }
            .is_some_and(|header| crate::gc_type_is_object!(header.obj_type))
    {
        Some(jv.as_pointer::<ObjectHeader>() as *mut ObjectHeader)
    } else {
        None
    };
    assertion_error_from_options(receiver, options)
}

fn assertion_error_from_options(receiver: Option<*mut ObjectHeader>, options: f64) -> f64 {
    let opts_is_obj = {
        let jv = crate::value::JSValue::from_bits(options.to_bits());
        jv.is_pointer() && !jv.as_pointer::<u8>().is_null()
    };
    if !opts_is_obj {
        let message = format!(
            "The \"options\" argument must be of type object. Received {}",
            crate::fs::validate::describe_received(options)
        );
        crate::fs::validate::throw_type_error_with_code(&message, "ERR_INVALID_ARG_TYPE");
    }
    {
        let read = |key: &str| -> f64 {
            let key_ptr = crate::string::js_string_from_bytes(key.as_ptr(), key.len() as u32);
            let obj_ptr =
                crate::value::JSValue::from_bits(options.to_bits()).as_pointer::<ObjectHeader>();
            let v = crate::object::js_object_get_field_by_name_f64(obj_ptr, key_ptr);
            f64::from_bits(v.to_bits())
        };
        let actual = read("actual");
        let expected = read("expected");
        let operator_v = read("operator");
        let message_v = read("message");
        let operator_str = if is_null_or_undefined(operator_v) {
            String::new()
        } else {
            value_to_string(operator_v)
        };
        let (message, generated) = if is_null_or_undefined(message_v) {
            // Node's generated default for a directly-constructed
            // AssertionError is the comparison summary
            // `<actual> <operator> <expected>`, with each absent operand and
            // the operator itself rendered via String() (`undefined` when
            // missing). E.g. `{}` -> "undefined undefined undefined",
            // `{actual:1,expected:2,operator:"==="}` -> "1 === 2".
            let summary = format!(
                "{} {} {}",
                value_to_string(actual),
                value_to_string(operator_v),
                value_to_string(expected)
            );
            (summary, true)
        } else {
            (value_to_string(message_v), false)
        };
        assertion_error_on(
            receiver,
            message,
            actual,
            expected,
            &operator_str,
            generated,
        )
    }
}

fn assert_option_bool(options: f64, key: &str) -> Option<bool> {
    if gc_type_of(options) != Some(crate::gc::GC_TYPE_OBJECT) {
        return None;
    }
    let value = read_property(options, key);
    if crate::value::JSValue::from_bits(value.to_bits()).is_undefined() {
        None
    } else {
        Some(crate::value::js_is_truthy(value) != 0)
    }
}

/// `new assert.Assert(options)` constructor. Instances are represented as
/// native-module namespace objects with private module names that encode the
/// option-sensitive dispatch mode.
#[unsafe(no_mangle)]
pub extern "C" fn js_assert_assert_ctor(options: f64) -> f64 {
    let strict = assert_option_bool(options, "strict").unwrap_or(true);
    let skip_prototype = assert_option_bool(options, "skipPrototype").unwrap_or(false);
    let module_name = match (strict, skip_prototype) {
        (false, false) => "assert.instance",
        (false, true) => "assert.instance.skip",
        (true, false) => "assert/strict.instance",
        (true, true) => "assert/strict.instance.skip",
    };
    let instance = js_create_native_module_namespace(module_name.as_ptr(), module_name.len());
    let jv = crate::value::JSValue::from_bits(instance.to_bits());
    if jv.is_pointer() {
        let obj = jv.as_pointer::<ObjectHeader>() as *mut ObjectHeader;
        if !obj.is_null() {
            let ctor = super::native_module::assert_assert_export(0);
            let key = crate::string::js_string_from_bytes(
                b"constructor".as_ptr(),
                "constructor".len() as u32,
            );
            super::define_builtin_data_property(
                obj,
                key,
                ctor,
                "constructor".to_string(),
                super::PropertyAttrs::new(true, false, true),
            );
        }
    }
    instance
}

#[unsafe(no_mangle)]
pub extern "C" fn js_assert_if_error(value: f64) -> f64 {
    if is_null_or_undefined(value) {
        return undefined_f64();
    }
    throw_assertion(if_error_message(value), value, null_f64(), "ifError", false)
}

#[cfg(all(test, feature = "regex-engine"))]
mod regexp_matcher_tests {
    use super::*;

    fn jsstr(bytes: &[u8]) -> *mut crate::StringHeader {
        crate::string::js_string_from_bytes(bytes.as_ptr(), bytes.len() as u32)
    }

    fn error_value(message: &[u8]) -> f64 {
        let err = crate::error::js_error_new_with_message(jsstr(message));
        crate::value::js_nanbox_pointer(err as i64)
    }

    fn regexp_value(pattern: &[u8]) -> f64 {
        let re = crate::regex::js_regexp_new(jsstr(pattern), jsstr(b""));
        crate::value::js_nanbox_pointer(re as i64)
    }

    /// Node tests a RegExp matcher against `String(thrown)` only. An anchored
    /// pattern that matches the bare message must NOT match, because
    /// `String(new Error("nope"))` is `"Error: nope"`.
    #[test]
    fn regexp_matcher_tests_the_stringified_error_not_the_message() {
        let thrown = error_value(b"nope");
        assert!(!expected_error_matches(thrown, regexp_value(b"^nope")));
        assert!(expected_error_matches(
            thrown,
            regexp_value(b"^Error: nope$")
        ));
    }

    /// A RegExp is a terminal matcher category: a non-match returns `false` so
    /// the caller reports an `AssertionError`, instead of falling through to
    /// `js_instanceof_dynamic(thrown, regexp)`, which throws a `TypeError`.
    #[test]
    fn non_matching_regexp_is_terminal() {
        assert!(!expected_error_matches(
            error_value(b"nope"),
            regexp_value(b"will-not-match")
        ));
    }

    /// An arrow-function validator has no `prototype`; Node skips the
    /// `instanceof` check and calls it. It must not throw a TypeError.
    #[test]
    fn arrow_validator_without_prototype_is_called() {
        extern "C" fn accept_all(
            _closure: *const crate::closure::ClosureHeader,
            _this: crate::closure::JsThis,
            _arg: f64,
        ) -> f64 {
            f64::from_bits(crate::value::JSValue::bool(true).bits())
        }
        let validator = crate::closure::js_closure_alloc(crate::fn_info!(accept_all, 1), 0);
        let validator = crate::value::js_nanbox_pointer(validator as i64);
        assert!(expected_error_matches(error_value(b"x"), validator));
    }

    /// An object validator compares every own key, including fields an Error
    /// subclass sets (`{ status: 503 }`), not only name/message/code/errno.
    #[test]
    fn object_validator_compares_custom_fields() {
        let thrown = error_value(b"x");
        let thrown_ptr =
            crate::value::JSValue::from_bits(thrown.to_bits()).as_pointer::<ObjectHeader>();
        crate::object::js_object_set_field_by_name(thrown_ptr as *mut _, jsstr(b"status"), 503.0);
        let validator = crate::object::js_object_alloc(0, 1);
        crate::object::js_object_set_field_by_name(validator, jsstr(b"status"), 503.0);
        let validator = crate::value::js_nanbox_pointer(validator as i64);
        assert!(expected_error_matches(thrown, validator));
        let other = crate::object::js_object_alloc(0, 1);
        crate::object::js_object_set_field_by_name(other, jsstr(b"status"), 400.0);
        let other = crate::value::js_nanbox_pointer(other as i64);
        assert!(!expected_error_matches(thrown, other));
    }

    /// `assert.throws(fn, "label")`: the string is the message, unless it is
    /// what was thrown.
    #[test]
    fn a_string_second_argument_is_the_message() {
        let check = |label: &str| {
            crate::exception::catch_js_throw(|| {
                expects_error(
                    Some(error_value(b"x")),
                    string_f64(label),
                    undefined_f64(),
                    "throws",
                )
            })
        };
        assert!(check("label").is_ok());
        let error = check("x").expect_err("the thrown message is ambiguous");
        assert_eq!(
            value_to_string(read_property(error, "code")),
            "ERR_AMBIGUOUS_ARGUMENT"
        );
    }

    /// Every listed key counts, and loose equality is not enough.
    #[test]
    fn object_validator_keys_are_strict() {
        let thrown = crate::object::js_object_alloc(0, 1);
        crate::object::js_object_set_field_by_name(thrown, jsstr(b"status"), 503.0);
        let thrown = crate::value::js_nanbox_pointer(thrown as i64);
        let matches = |status: f64, code: Option<f64>| {
            let validator = crate::object::js_object_alloc(0, 2);
            crate::object::js_object_set_field_by_name(validator, jsstr(b"status"), status);
            if let Some(code) = code {
                crate::object::js_object_set_field_by_name(validator, jsstr(b"code"), code);
            }
            expected_error_matches(thrown, crate::value::js_nanbox_pointer(validator as i64))
        };
        assert!(matches(503.0, None));
        assert!(!matches(string_f64("503"), None));
        assert!(!matches(503.0, Some(null_f64())));
        assert!(!matches(503.0, Some(undefined_f64())), "absent key");
        assert!(!deep_same_value(0.0, -0.0));
        assert!(deep_same_value(f64::NAN, f64::NAN));
    }

    /// A validation function's exception is not a mismatch.
    #[test]
    fn a_throwing_validator_is_not_a_mismatch() {
        extern "C" fn refuse(
            _closure: *const crate::closure::ClosureHeader,
            _this: crate::closure::JsThis,
            _arg: f64,
        ) -> f64 {
            crate::fs::validate::throw_type_error_with_code("refused", "ERR_TEST")
        }
        let validator = crate::closure::js_closure_alloc(crate::fn_info!(refuse, 1), 0);
        let validator = crate::value::js_nanbox_pointer(validator as i64);
        let error = crate::exception::catch_js_throw(|| {
            expected_error_matches(error_value(b"x"), validator)
        })
        .expect_err("the validator's own error");
        assert_eq!(value_to_string(read_property(error, "code")), "ERR_TEST");
    }

    /// A RegExp *value on a validator key* is a different matcher and is still
    /// tested against that property, not against the stringified error.
    #[test]
    fn validator_key_regexp_still_tests_the_property() {
        let thrown = error_value(b"bad value");
        let validator = crate::object::js_object_alloc(0, 1);
        crate::object::js_object_set_field_by_name(
            validator,
            jsstr(b"message"),
            regexp_value(b"^bad"),
        );
        let validator = crate::value::js_nanbox_pointer(validator as i64);
        assert!(expected_error_matches(thrown, validator));
    }
}
