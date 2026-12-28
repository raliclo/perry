//! The functions a `tls.Server` asks about a client before its handshake.

use super::*;

/// Asks the server's `SNICallback` about the name a client sent. The answer
/// goes to [`turnloop_server::answer_name`], now or later. As in Node, refusing
/// the client is destroying its socket.
pub(super) unsafe fn ask_name(server_id: i64, socket_id: i64, name: &str) {
    let callback = servers()
        .lock()
        .unwrap()
        .get(&server_id)
        .map_or(0, |server| server.sni_callback);
    if callback == 0 {
        return turnloop_server::answer_name(socket_id, None);
    }
    let answer = perry_runtime::closure::js_closure_alloc(
        perry_runtime::fn_info!(answered, 2; with_declared(2)),
        1,
    );
    perry_runtime::closure::closure_set_capture_word(answer, 0, socket_id);
    let asked = perry_ext_net::ask_name(
        nanbox_handle(callback),
        nanbox_handle(socket_id),
        name,
        js_nanbox_pointer(answer as i64),
    );
    if let Err(thrown) = asked {
        flow::destroy(socket_id, thrown);
    }
}

/// `callback(error, context)`. Only the first answer to a client that still
/// waits counts.
extern "C" fn answered(
    closure: *const ClosureHeader,
    _this: perry_runtime::closure::JsThis,
    error: f64,
    context: f64,
) -> f64 {
    // SAFETY: the closure has the one capture `ask_name` gave it, and both
    // arguments are live.
    unsafe {
        let socket_id = perry_runtime::closure::js_closure_get_capture_ptr(closure, 0);
        let Some(server) = turnloop_server::waits(socket_id) else {
            return undefined();
        };
        if perry_runtime::value::js_is_truthy(error) != 0 {
            flow::destroy(socket_id, error);
            return undefined();
        }
        match server.read_answer(context) {
            Ok(chosen) => turnloop_server::answer_name(socket_id, chosen),
            Err((_, message)) => {
                flow::destroy(socket_id, build_error_object(&message));
            }
        }
        undefined()
    }
}
