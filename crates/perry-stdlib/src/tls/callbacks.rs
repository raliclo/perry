//! The functions a `tls.Server` asks about a client before its handshake.

use super::*;

/// Asks the server's `SNICallback` about the name a client sent. The answer
/// goes to [`turnloop_server::answer_name`], now or later.
pub(super) unsafe fn ask_name(server_id: i64, socket_id: i64, name: &str) {
    let callback = servers()
        .lock()
        .unwrap()
        .get(&server_id)
        .map_or(0, |server| server.sni_callback);
    if callback == 0 {
        return turnloop_server::answer_name(socket_id, Ok(None));
    }
    // What the callback has as `this`; the end of the handshake replaces it.
    let socket = failed_server_socket(server_id, Some(name.to_string()));
    sockets().lock().unwrap().insert(socket_id, socket);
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
        turnloop_server::answer_name(socket_id, Err(refusal(thrown)));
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
        let answer = if perry_runtime::value::js_is_truthy(error) != 0 {
            Err(refusal(error))
        } else {
            ServerOptions::read_answer(context).map_err(|(_, message)| message)
        };
        turnloop_server::answer_name(socket_id, answer);
        undefined()
    }
}

unsafe fn refusal(error: f64) -> String {
    let scope = perry_ffi::TransientRootScope::enter();
    let error = scope.root_nanbox(error);
    pointer_addr(error.get())
        .and_then(|_| value_to_string(object_field(error.get(), "message")))
        .or_else(|| value_to_string(error.get()))
        .unwrap_or_default()
}
