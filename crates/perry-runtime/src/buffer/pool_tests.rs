//! The Buffer pool is untransferable, as node's `createPool()` marks it.
//! Detaching it would wipe every unrelated Buffer placed in the same pool.
use super::{bytes, pool, store, BufferHeader};
use crate::gc::RuntimeHandleScope;
use crate::value::JSValue;

fn boxed(addr: usize) -> f64 {
    crate::value::js_nanbox_pointer(addr as i64)
}

fn fill(view: *mut BufferHeader, text: &[u8]) {
    bytes::no_gc(|scope| unsafe {
        bytes::bytes_mut(boxed(view as usize), scope)
            .unwrap()
            .copy_from_slice(text)
    });
}

fn read(view: usize) -> Vec<u8> {
    bytes::no_gc(|scope| bytes::bytes(boxed(view), scope).unwrap().to_vec())
}

#[test]
fn pooled_backing_refuses_every_transfer_and_keeps_neighbours() {
    let _lock = crate::gc::global_side_table_test_lock();
    crate::gc::register_runtime_handle_root_scanner_for_tests();
    crate::clone_markers::reset_for_tests();
    pool::reset_for_test();
    crate::object::native_module::set_buffer_pool_size(8192.0);
    let scope = RuntimeHandleScope::new();
    let a = scope.root_raw_mut_ptr(pool::copy(2));
    let b = scope.root_raw_mut_ptr(pool::copy(5));
    fill(a.get_raw_mut_ptr(), b"hi");
    fill(b.get_raw_mut_ptr(), b"there");
    let owner = unsafe { store::owner(a.get_raw_mut_ptr::<BufferHeader>() as usize) };
    assert_eq!(
        unsafe { store::owner(b.get_raw_mut_ptr::<BufferHeader>() as usize) },
        owner
    );
    assert!(crate::clone_markers::is_untransferable(boxed(owner)));

    // structuredClone / postMessage transfer list.
    let refused = unsafe {
        crate::thread::serialize_message(JSValue::pointer(owner as *mut u8).bits(), &[owner], None)
    };
    assert_eq!(
        refused.err().as_deref(),
        Some("Cannot transfer object of unsupported type.")
    );
    // ArrayBuffer.prototype.transfer and transferToFixedLength.
    for preserve in [true, false] {
        let thrown = crate::exception::catch_thrown(|| {
            super::detach::array_buffer_transfer(owner, &[], preserve)
        });
        assert!(thrown.is_err());
    }
    #[cfg(feature = "native-host-objects")]
    assert_eq!(
        crate::object::host_structured_clone::perry_host_structured_detach_array_buffer_v1(
            JSValue::pointer(owner as *mut u8).bits()
        ),
        2
    );

    assert!(!super::is_detached_buffer(owner));
    assert_eq!(read(a.get_raw_mut_ptr::<BufferHeader>() as usize), b"hi");
    assert_eq!(read(b.get_raw_mut_ptr::<BufferHeader>() as usize), b"there");
    pool::reset_for_test();
    crate::clone_markers::reset_for_tests();
}

#[test]
fn unpooled_array_buffer_still_transfers() {
    let _lock = crate::gc::global_side_table_test_lock();
    crate::gc::register_runtime_handle_root_scanner_for_tests();
    let scope = RuntimeHandleScope::new();
    let source = scope.root_raw_mut_ptr(super::js_array_buffer_new(8));
    let addr = source.get_raw_mut_ptr::<BufferHeader>() as usize;
    assert!(!crate::clone_markers::is_untransferable(boxed(addr)));
    let message = unsafe {
        crate::thread::serialize_message(JSValue::pointer(addr as *mut u8).bits(), &[addr], None)
    };
    assert!(message.is_ok());
    assert!(super::is_detached_buffer(addr));
}
