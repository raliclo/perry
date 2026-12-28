//! The functions a `tls.Server` asks about a client before its handshake.

use perry_ext_net::Question;

use super::turnloop_server::{Answer, Refusal, answer};
use super::*;

/// Asks a callback of the server. What it answers goes to
/// [`turnloop_server::answer`], now or, from `SNICallback`, later.
pub(super) unsafe fn ask(server_id: i64, socket_id: i64, question: Question) {
    let (sni_callback, alpn_callback) = servers()
        .lock()
        .unwrap()
        .get(&server_id)
        .map(|server| (server.sni_callback, server.alpn_callback))
        .unwrap_or_default();
    let (callback, name) = match &question {
        Question::Name(name) => (sni_callback, Some(name)),
        Question::Protocol(name, _) => (alpn_callback, name.as_ref()),
    };
    if callback == 0 {
        return answer(
            socket_id,
            Ok(match question {
                Question::Name(_) => Answer::Context(None),
                Question::Protocol(..) => Answer::Protocol(None),
            }),
        );
    }
    let scope = perry_ffi::TransientRootScope::enter();
    let callback = scope.root_nanbox(nanbox_handle(callback));
    // What the callbacks have as `this`; the end of the handshake replaces it.
    let socket = failed_server_socket(server_id, name.cloned());
    sockets().lock().unwrap().entry(socket_id).or_insert(socket);
    match question {
        Question::Name(name) => {
            let answer = perry_runtime::closure::js_closure_alloc(
                perry_runtime::fn_info!(answered, 2; with_declared(2)),
                1,
            );
            perry_runtime::closure::closure_set_capture_word(answer, 0, socket_id);
            let asked = perry_ext_net::ask_name(
                callback.get(),
                nanbox_handle(socket_id),
                &name,
                js_nanbox_pointer(answer as i64),
            );
            if let Err(thrown) = asked {
                self::answer(socket_id, Err(refusal(thrown)));
            }
        }
        Question::Protocol(name, offered) => {
            let socket = nanbox_handle(socket_id);
            let chosen =
                perry_ext_net::ask_protocol(callback.get(), socket, name.as_deref(), &offered);
            let chosen = chosen.map(Answer::Protocol);
            answer(socket_id, chosen.map_err(|thrown| refusal(thrown)));
        }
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
    // SAFETY: the closure has the one capture `ask` gave it, and both
    // arguments are live.
    unsafe {
        let socket_id = perry_runtime::closure::js_closure_get_capture_ptr(closure, 0);
        let chosen = if perry_runtime::value::js_is_truthy(error) != 0 {
            Err(refusal(error))
        } else {
            ServerOptions::read_answer(context)
                .map(Answer::Context)
                .map_err(|(_, message)| Refusal {
                    message,
                    code: None,
                })
        };
        answer(socket_id, chosen);
        undefined()
    }
}

unsafe fn refusal(error: f64) -> Refusal {
    let scope = perry_ffi::TransientRootScope::enter();
    let error = scope.root_nanbox(error);
    let field = |name| {
        pointer_addr(error.get()).and_then(|_| value_to_string(object_field(error.get(), name)))
    };
    Refusal {
        message: field("message")
            .or_else(|| value_to_string(error.get()))
            .unwrap_or_default(),
        code: field("code"),
    }
}
