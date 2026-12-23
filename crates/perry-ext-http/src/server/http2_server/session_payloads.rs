//! The record of a closed session: it stays readable for as long as the program
//! holds the session, and is dropped once a full trace finds nothing that names
//! it.
//!
//! Its id is then given to another session. So what native code keeps of a
//! closed session is either cleared here (its streams) or named to the trace
//! (`name_session`: the route of a response, a queued event).

use perry_ffi::handle_lifecycle::ParkedPayloadOwner;
use perry_ffi::{Handle, JsValue, NativeRegistrationIdentity};

use super::{Http2SessionHandle, Http2StreamHandle, TAG_UNDEFINED};

struct ClosedSessions;

static CLOSED_SESSIONS: ClosedSessions = ClosedSessions;

/// `session` emits its `'close'`. It lets go of its socket and its streams.
pub(super) fn park(session: Handle) {
    if let Some(record) = perry_ffi::get_handle_mut::<Http2SessionHandle>(session) {
        record.socket_value = f64::from_bits(TAG_UNDEFINED);
        record.socket_incarnation = None;
    }
    perry_ffi::iter_handles_of_mut::<Http2StreamHandle, _>(|stream| {
        if stream.session_handle == session {
            stream.session_handle = 0;
        }
    });
    perry_ffi::park_reclaimable_ffi(session, &CLOSED_SESSIONS);
}

/// Keep `session` for a holder that has it as a number.
pub(crate) fn name_session(session: Handle, visitor: &mut perry_ffi::GcRootVisitor<'_>) {
    if session != 0 {
        visitor.visit_nanbox_u64_slot(&mut JsValue::from_handle(session as u64).bits());
    }
}

impl ParkedPayloadOwner for ClosedSessions {
    fn release(&self, identity: NativeRegistrationIdentity) {
        // Strings, maps and closure addresses: dropping runs no JS.
        drop(perry_ffi::release_reclaimed_payload(identity));
    }

    /// The slots `scan_http_server_roots` visits for a live session.
    fn edges(&self, id: Handle, out: &mut Vec<u64>) {
        out.extend(perry_ffi::native_handle_props(id));
        let _ =
            perry_ffi::with_handle::<Http2SessionHandle, _, _>(id, |session| {
                let callbacks = session.listeners.values().flatten();
                let callbacks = callbacks
                    .chain(&session.close_callbacks)
                    .chain(session.ping_sent.iter().map(|(_, callback)| callback))
                    .chain(
                        session
                            .settings_sent
                            .iter()
                            .map(|(_, _, callback)| callback),
                    )
                    .chain([&session.timeout_callback]);
                out.extend(callbacks.filter(|callback| **callback > 0).map(|callback| {
                    JsValue::from_object_ptr(*callback as usize as *mut u8).bits()
                }));
            });
    }
}

#[cfg(test)]
mod tests {
    use perry_ffi::{drop_handle, get_handle, handle_exists, register_handle};

    use super::super::{
        emit_session_close, register_turnloop_stream_handle, test_client_session, Http2StreamHandle,
    };
    use crate::server::request::handle_to_pointer_f64;

    /// Two full collections: the first ages a parked id, the second decides it.
    fn collect() {
        perry_runtime::gc::js_gc_collect();
        perry_runtime::gc::js_gc_collect();
    }

    #[test]
    fn a_closed_session_lives_while_something_names_it() {
        let _serial = crate::tests::GC_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // The collector, its roots and the parked ids belong to a thread.
        let mutator = std::thread::spawn(|| {
            perry_runtime::gc::gc_init();
            perry_ffi::gc_register_mutable_root_scanner_named(
                "perry-ext-http-server",
                crate::server::scan_http_server_roots,
            );
            let [open, dropped, held, answered] =
                std::array::from_fn(|_| register_handle(test_client_session(0)));
            let stream = register_turnloop_stream_handle(dropped, 0, 1, Vec::new());
            for session in [dropped, held, answered] {
                emit_session_close(session);
            }
            assert_eq!(
                get_handle::<Http2StreamHandle>(stream)
                    .unwrap()
                    .session_handle,
                0
            );
            let response =
                crate::server::response::alloc_server_response_for_turnloop(answered, 1, 0);
            let scope = perry_ffi::TransientRootScope::enter();
            let _held = scope.root_nanbox(handle_to_pointer_f64(held));

            collect();
            let live = [open, dropped, held, answered].map(handle_exists);
            assert_eq!(live, [true, false, true, true]);

            assert!(drop_handle(response));
            collect();
            assert!(!handle_exists(answered));
            drop_handle(open);
            drop_handle(stream);
        });
        mutator.join().unwrap();
    }
}
