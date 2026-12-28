//! `SNICallback` and `ALPNCallback` of a server: rustls picks a certificate and
//! a protocol while it reads the ClientHello and cannot wait for the program, so
//! the hello is read ahead and the handshake starts once the program answered.

use std::collections::VecDeque;

use rustls::server::{Accepted as Hello, Acceptor};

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
    questions: VecDeque<Question>,
    asks_name: bool,
    asks_protocol: bool,
    tls13: bool,
    owes_name: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Question {
    /// For `SNICallback`.
    Name(String),
    /// For `ALPNCallback`: the name, if the client sent one, and its protocols.
    Protocol(Option<String>, Vec<Vec<u8>>),
}

/// What to do after some more bytes of the client, or after an answer.
#[derive(Debug, PartialEq, Eq)]
pub enum Asked {
    /// Nothing yet: the hello is incomplete, or the answer is missing.
    Wait,
    /// Ask the program, then go on with [`Asking::next`].
    Ask(Question),
    /// Nothing left to ask: hand these bytes to the session.
    Start(Vec<u8>),
}

impl Asking {
    pub fn of(tls: &ServerTls) -> Option<Box<Self>> {
        (tls.asks_name || tls.asks_protocol).then(|| {
            Box::new(Self {
                hello: Some(Acceptor::default()),
                sent: Vec::new(),
                questions: VecDeque::new(),
                asks_name: tls.asks_name,
                asks_protocol: tls.asks_protocol,
                tls13: tls.default.read().unwrap().tls13,
                owes_name: false,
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
                return self.next();
            }
            match hello.accept() {
                Ok(None) => {}
                Ok(Some(hello)) => {
                    self.read(&hello);
                    return self.next();
                }
                Err(_) => return self.next(),
            }
        }
        Asked::Wait
    }

    fn read(&mut self, hello: &Hello) {
        let hello = hello.client_hello();
        // rustls gives the name in lower case.
        let name = hello.server_name().map(|name| {
            perry_tls_session::sent_server_name(&self.sent).unwrap_or_else(|| name.to_owned())
        });
        let protocols = hello.alpn().filter(|_| self.asks_protocol);
        let protocols = protocols.map(|offered| offered.map(<[u8]>::to_vec).collect());
        self.questions
            .extend(protocols.map(|offered| Question::Protocol(name.clone(), offered)));
        if let Some(name) = name.filter(|_| self.asks_name) {
            let name = Question::Name(name);
            // The order of OpenSSL.
            if self.tls13 && offers_tls13(&hello) {
                self.questions.push_back(name);
            } else {
                self.questions.push_front(name);
            }
        }
    }

    /// What follows the hello or an answer.
    pub fn next(&mut self) -> Asked {
        self.hello = None;
        let question = self.questions.pop_front();
        self.owes_name = matches!(question, Some(Question::Name(_)));
        match question {
            Some(question) => Asked::Ask(question),
            None => Asked::Start(std::mem::take(&mut self.sent)),
        }
    }

    /// `ALPNCallback` refused the client: nobody else is asked about it.
    pub fn refused(&mut self) {
        self.questions.clear();
    }

    /// Whether `SNICallback` was asked and did not answer yet.
    pub fn owes_name(&self) -> bool {
        self.owes_name
    }

    pub fn retained_bytes(&self) -> usize {
        size_of::<Self>() + self.sent.capacity()
    }
}

impl Accepted {
    /// A callback is asked about a client that sent `name`.
    pub fn asked(&self, name: &str) {
        let _ = self.requested_name.set(name.to_owned());
    }

    /// What this connection handshakes with once `ALPNCallback` answered; `None`
    /// refuses all protocols of the client.
    pub fn speaking(self: &Arc<Self>, protocol: Option<Vec<u8>>) -> Arc<ServerConfig> {
        let mut config = (*self.default.config).clone();
        // No client offers an empty name, so that one fails the handshake.
        config.alpn_protocols = vec![protocol.unwrap_or_default()];
        config.cert_resolver = self.clone();
        Arc::new(config)
    }

    /// `socket.setKeyCert(context)` in a callback: what this connection serves.
    /// Who judges the client stays the same.
    pub fn set_key_cert(&self, options: ServerOptions) -> Result<(), OptionError> {
        let context = self.server.context(ServerOptions {
            version_mask: 0,
            ..options
        })?;
        *self.key_cert.lock().unwrap() = context.selected_by_name().map(Arc::new);
        Ok(())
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

/// Calls the `ALPNCallback` of a server, as Node with the socket as `this`. The
/// answer is one of the `offered` protocols, or `None` to refuse them all. Err
/// is what the callback threw, or Node's error for another answer.
///
/// # Safety
/// `callback` is a live closure and `socket` a live JS value.
pub unsafe fn ask_protocol(
    callback: f64,
    socket: f64,
    servername: Option<&str>,
    offered: &[Vec<u8>],
) -> Result<Option<Vec<u8>>, f64> {
    use crate::payload_transport::{boxed_addr, own_set};
    unsafe extern "C-unwind" {
        fn js_closure_unbox_callee_checked_rebind(callee: f64, receiver: f64) -> i64;
    }
    let scope = perry_ffi::TransientRootScope::enter();
    let [callback, socket] = [callback, socket].map(|it| scope.root_nanbox(it));
    let names: Vec<_> = offered
        .iter()
        .map(|it| String::from_utf8_lossy(it))
        .collect();
    let mut protocols = scope.root_addr(unsafe { perry_ffi::js_array_alloc(0) } as i64);
    for name in &names {
        let name = crate::payload_events::string(name);
        let array = protocols.get() as *mut perry_ffi::ArrayHeader;
        // SAFETY: both were read after the last allocation.
        let longer = unsafe {
            perry_ffi::js_array_push(array, perry_ffi::JsValue::from_bits(name.to_bits()))
        };
        protocols = scope.root_addr(longer as i64);
    }
    let argument = scope.root_nanbox(f64::from_bits(perry_ffi::alloc_object().bits()));
    let servername = servername.map_or(
        f64::from_bits(perry_ffi::JsValue::FALSE.bits()),
        crate::payload_events::string,
    );
    own_set(argument.get(), "servername", servername);
    own_set(argument.get(), "protocols", boxed_addr(protocols.get()));
    let selected = perry_ffi::catch_throw(|| unsafe {
        let callee = js_closure_unbox_callee_checked_rebind(callback.get(), socket.get());
        perry_ffi::JsClosure::from_raw(callee as *const perry_ffi::RawClosureHeader)
            .call1(perry_ffi::JsThis::from_f64(socket.get()), argument.get())
    })?;
    let value = perry_ffi::JsValue::from_bits(selected.to_bits());
    if value.is_undefined() {
        return Ok(None);
    }
    let selected = scope.root_nanbox(selected);
    let text = value
        .is_any_string()
        .then(|| unsafe { crate::jsvalue_to_owned_string(selected.get()) })
        .flatten();
    if let Some(at) = text.and_then(|text| names.iter().position(|it| *it == text)) {
        return Ok(Some(offered[at].clone()));
    }
    perry_ffi::catch_throw(|| {
        unsafe extern "C-unwind" {
            fn js_jsvalue_to_string(value: f64) -> *const perry_ffi::StringHeader;
        }
        // SAFETY: the value is live, and its text is copied at once.
        let text = unsafe {
            let text = js_jsvalue_to_string(selected.get());
            perry_ffi::read_string(perry_ffi::JsString::from_raw(text.cast_mut()))
                .unwrap_or_default()
                .to_owned()
        };
        perry_ffi::throw_with_code(
            &format!(
                "ALPN callback returned a value ({text}) that did not match any of the client's offered protocols ({})",
                names.join(", ")
            ),
            "ERR_TLS_ALPN_CALLBACK_INVALID_RESULT",
            perry_ffi::ErrorKind::TypeError,
        )
    })
    .map(|_: f64| None)
}
