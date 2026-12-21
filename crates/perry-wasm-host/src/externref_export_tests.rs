//! Exports whose signatures carry `externref` (#17167).

use super::*;

/// `(module (func (export "id") (param externref) (result externref) local.get 0))`.
const EXTERNREF_ID_WASM: &[u8] = &[
    0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x06, 0x01, 0x60, 0x01, 0x6f, 0x01, 0x6f,
    0x03, 0x02, 0x01, 0x00, 0x07, 0x06, 0x01, 0x02, 0x69, 0x64, 0x00, 0x00, 0x0a, 0x06, 0x01, 0x04,
    0x00, 0x20, 0x00, 0x0b,
];

#[test]
fn an_externref_export_round_trips_its_payload_and_null() {
    let module = compile(EXTERNREF_ID_WASM).expect("compile");
    let mut inst = instantiate(&module).expect("instantiate");
    for payload in [Some(5), Some(0), None] {
        assert_eq!(
            call_export(&mut inst, "id", &[WasmVal::ExternRef(payload)]).expect("id"),
            vec![WasmVal::ExternRef(payload)]
        );
    }
    let err = call_export(&mut inst, "id", &[WasmVal::I32(1)]).unwrap_err();
    assert!(
        matches!(err, WasmHostError::UnsupportedSignature(_)),
        "{err}"
    );
}

#[test]
fn the_c_abi_reports_externref_parameters_and_carries_their_payloads() {
    let module = compile(EXTERNREF_ID_WASM).expect("compile");
    let inst = Box::into_raw(Box::new(instantiate(&module).expect("instantiate")));
    let handle = perry_wasm_host_instance_export_handle(inst, b"id".as_ptr().cast(), 2);
    assert_ne!(handle, 0);
    let mut params = [WASM_VAL_KIND_NONE; 4];
    assert_eq!(
        perry_wasm_host_instance_export_param_kinds(inst, handle, params.as_mut_ptr(), 4),
        1
    );
    assert_eq!(params[0], WASM_VAL_KIND_EXTERNREF);
    assert_eq!(
        perry_wasm_host_instance_export_param_kinds(inst, handle + 1, params.as_mut_ptr(), 4),
        usize::MAX
    );
    for payload in [7u64, JS_NULL_BITS] {
        let (mut out_kind, mut out_bits, mut out_count) = (WASM_VAL_KIND_NONE, 0u64, 0usize);
        let mut err = std::ptr::null_mut();
        let ok = perry_wasm_host_call_export_by_handle(
            inst,
            handle,
            &WASM_VAL_KIND_EXTERNREF,
            &payload,
            1,
            &mut out_kind,
            &mut out_bits,
            1,
            &mut out_count,
            &mut err,
        );
        assert_eq!(ok, 1);
        assert_eq!(
            (out_kind, out_bits, out_count),
            (WASM_VAL_KIND_EXTERNREF, payload, 1)
        );
    }
    perry_wasm_host_instance_drop(inst);
}
