//! `SNICallback` of a server: rustls picks a certificate while it reads the
//! ClientHello and cannot wait for one, so the hello is read ahead and the
//! handshake starts once the program answered.

use rustls::server::Acceptor;

use super::*;

/// What is kept of a client that does not wait for the answer. The rest is lost,
/// so its handshake fails; it never starts without the answer.
const LIMIT: usize = 1024 * 1024;

/// A connection whose handshake has not started. Only a server with a callback
/// makes one.
pub struct Asking {
    /// `None` once the hello was read.
    hello: Option<Acceptor>,
    sent: Vec<u8>,
}

/// What to do after some more bytes of the client.
#[derive(Debug, PartialEq, Eq)]
pub enum Asked {
    /// Nothing yet: the hello is incomplete, or the answer is missing.
    Wait,
    /// Ask `SNICallback` about this name, then take [`Asking::sent`].
    Name(String),
    /// Nothing to ask: hand these bytes to the session.
    Start(Vec<u8>),
}

impl Asking {
    pub fn of(tls: &ServerTls) -> Option<Box<Self>> {
        tls.asks_name.then(|| {
            Box::new(Self {
                hello: Some(Acceptor::default()),
                sent: Vec::new(),
            })
        })
    }

    pub fn receive(&mut self, mut bytes: &[u8]) -> Asked {
        let Some(hello) = &mut self.hello else {
            let room = LIMIT.saturating_sub(self.sent.len());
            self.sent.extend_from_slice(&bytes[..bytes.len().min(room)]);
            return Asked::Wait;
        };
        self.sent.extend_from_slice(bytes);
        while !bytes.is_empty() {
            // One that fails here fails in the session too, which tells why.
            if !matches!(hello.read_tls(&mut bytes), Ok(1..)) {
                return self.start();
            }
            match hello.accept() {
                Ok(None) => {}
                Ok(Some(accepted)) => {
                    let name = accepted.client_hello().server_name().map(str::to_owned);
                    self.hello = None;
                    return name.map_or_else(|| self.start(), Asked::Name);
                }
                Err(_) => return self.start(),
            }
        }
        Asked::Wait
    }

    /// The bytes the session has to start with.
    pub fn sent(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.sent)
    }

    pub fn retained_bytes(&self) -> usize {
        size_of::<Self>() + self.sent.capacity()
    }

    fn start(&mut self) -> Asked {
        self.hello = None;
        Asked::Start(self.sent())
    }
}

impl Accepted {
    /// `SNICallback` was asked about `name`.
    pub fn asked(&self, name: &str) {
        let _ = self.requested_name.set(name.to_owned());
    }

    /// What `SNICallback` answered for this connection; `None` leaves the
    /// server's own context in charge. Its versions do not count, and without a
    /// certificate nothing of it does.
    pub fn answer(&self, options: Option<ServerOptions>) -> Result<(), OptionError> {
        let context = match options {
            Some(options) => self
                .server
                .context(ServerOptions {
                    version_mask: 0,
                    ..options
                })?
                .selected_by_name()
                .map(Arc::new),
            None => None,
        };
        let _ = self.answer.set(context);
        Ok(())
    }
}

impl ServerOptions {
    /// The context a program gave to the callback of `SNICallback`. Err has
    /// Node's text for a value that is none.
    ///
    /// # Safety
    /// `answer` is a live JS value.
    pub unsafe fn read_answer(answer: f64) -> Result<Option<Self>, OptionError> {
        // SAFETY: the caller's contract.
        unsafe {
            if !is_truthy(answer) {
                return Ok(None);
            }
            if !js_tls_is_secure_context(answer) {
                return Err(("", "Invalid SNI context".into()));
            }
            Ok(Some(Self::read_context(answer)))
        }
    }
}

/// Calls the `SNICallback` of a server, as Node with the socket as `this`.
/// `answer` is the function that it calls back. Err is what it threw.
///
/// # Safety
/// `callback` is a live closure, `socket` and `answer` are live JS values.
pub unsafe fn ask_name(callback: f64, socket: f64, name: &str, answer: f64) -> Result<(), f64> {
    unsafe extern "C-unwind" {
        fn js_closure_unbox_callee_checked_rebind(callee: f64, receiver: f64) -> i64;
    }
    let scope = perry_ffi::TransientRootScope::enter();
    let [callback, socket, answer] = [callback, socket, answer].map(|it| scope.root_nanbox(it));
    let name = scope.root_nanbox(crate::payload_events::string(name));
    let call = || unsafe {
        let callee = js_closure_unbox_callee_checked_rebind(callback.get(), socket.get());
        perry_ffi::JsClosure::from_raw(callee as *const perry_ffi::RawClosureHeader).call2(
            perry_ffi::JsThis::from_f64(socket.get()),
            name.get(),
            answer.get(),
        )
    };
    perry_ffi::catch_throw(call).map(drop)
}
