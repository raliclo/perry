//! A server response whose object is its only state, as node's is: born with
//! no native payload, its head rendered once into `_header`, its body sent
//! behind that same text. Whatever these entries do not cover attaches the
//! native state first ([`materialize`]) and takes the general path.
use super::response::ResponseState;
use super::response_payload::{self as heap, Key};
use super::turnloop_serve;
use super::types::{PTR_MASK, TAG_UNDEFINED};
use perry_ext_net::native_transport;
use perry_ffi::{JsValue, TransientRootScope};

unsafe extern "C" {
    fn js_node_http_response_lean_state(response: f64) -> f64;
    fn js_node_http_response_head_fields(response: f64, out: *mut u64) -> bool;
    fn js_node_http_plain_fields(value: f64, out: *mut u64, cap: u32) -> i32;
    fn js_node_http_response_set_status(response: f64, code: f64, message: f64);
    fn js_node_http_response_store_header(response: f64, head: f64);
    fn js_node_http_response_mark_ended(response: f64);
    fn js_get_property(object: f64, name_ptr: i64, name_len: i64) -> f64;
    fn js_array_pop_f64(arr: *mut perry_ffi::ArrayHeader) -> f64;
    fn js_doe_send_lean() -> bool;
}

const MAX_FIELDS: usize = 32;

/// `js_node_http_response_head_fields`' words.
#[repr(usize)]
enum Field {
    Header,
    StatusCode,
    StatusMessage,
    SendDate,
    StrictContentLength,
    Finished,
    MaxRequests,
    Req,
}
const FIELDS: usize = Field::Req as usize + 1;

fn value(handle: i64) -> f64 {
    super::request::handle_to_pointer_f64(handle)
}
fn state(handle: i64) -> Option<f64> {
    if (handle as usize) < perry_ffi::RECEIVER_HANDLE_FLOOR {
        return None;
    }
    let state = unsafe { js_node_http_response_lean_state(value(handle)) };
    (state.to_bits() != TAG_UNDEFINED).then_some(state)
}
pub(crate) fn is_lean(handle: i64) -> bool {
    state(handle).is_some()
}
/// The fields, and whether the response is still on its exact layout.
fn fields(handle: i64) -> ([JsValue; FIELDS], bool) {
    let mut out = [TAG_UNDEFINED; FIELDS];
    let on_layout = unsafe { js_node_http_response_head_fields(value(handle), out.as_mut_ptr()) };
    (out.map(JsValue::from_bits), on_layout)
}
fn state_slot(state: f64, key: Key) -> JsValue {
    unsafe {
        perry_ffi::js_array_get(
            (state.to_bits() & PTR_MASK) as *const perry_ffi::ArrayHeader,
            key as u32,
        )
    }
}

pub(crate) fn birth(socket: f64, seq: u64, req: f64) -> i64 {
    let Some(incarnation) = native_transport::incarnation(socket) else {
        return 0;
    };
    let mut state = [TAG_UNDEFINED; heap::KEYS];
    state[Key::Seq as usize] = JsValue::from_number(seq as f64).bits();
    state[Key::Incarnation as usize] = JsValue::from_number(incarnation).bits();
    unsafe { heap::alloc_lean(&state, socket, req) }
}

/// Whether the response's connection is gone; `None` when it has a native state.
pub(crate) fn receiver_gone(handle: i64) -> Option<bool> {
    state(handle).map(connection_gone)
}
fn connection_gone(state: f64) -> bool {
    let socket = f64::from_bits(state_slot(state, Key::Socket).bits());
    native_transport::incarnation(socket) != Some(state_slot(state, Key::Incarnation).to_number())
}

/// Whether the response ended; `None` when it has a native state.
pub(crate) fn ended(handle: i64) -> Option<bool> {
    state(handle)?;
    let (fields, _) = fields(handle);
    Some(is_true(fields[Field::Finished as usize]))
}

fn is_true(v: JsValue) -> bool {
    v.bits() == super::types::TAG_TRUE
}

/// The text of a string value, with `short` as the storage of an inline one.
/// Nothing may allocate while it is borrowed.
fn text(v: JsValue, short: &mut [u8; perry_ffi::SHORT_STRING_MAX_LEN]) -> Option<&[u8]> {
    if v.is_short_string() {
        let len = v.short_string_to_buf(short)?;
        return Some(&short[..len]);
    }
    if !v.is_string() {
        return None;
    }
    let raw = unsafe { perry_ffi::JsString::from_raw(v.as_string_ptr()) };
    perry_ffi::read_bytes(raw)
}

/// The program's headers of a response without native state: `name, value`
/// pairs behind the fixed keys of its private array.
fn pairs(state: f64) -> u32 {
    let array = (state.to_bits() & PTR_MASK) as *const perry_ffi::ArrayHeader;
    unsafe { perry_ffi::js_array_length(array) }.saturating_sub(heap::HEADER_VALUES_START) / 2
}
fn pair_slot(state: f64, at: u32) -> JsValue {
    let array = (state.to_bits() & PTR_MASK) as *const perry_ffi::ArrayHeader;
    unsafe { perry_ffi::js_array_get(array, heap::HEADER_VALUES_START + at) }
}

/// A value whose text is the same on every path: a safe integer.
fn integer(v: JsValue) -> Option<u64> {
    let n = v.is_number().then(|| v.to_number())?;
    // `-0` has the text "0" and is no declared length: the long way takes it.
    ((0.0..=9_007_199_254_740_991.0).contains(&n) && n.fract() == 0.0 && n.is_sign_positive())
        .then_some(n as u64)
}

/// Plain ASCII without a control character but the tab.
fn is_plain_value(text: &[u8]) -> bool {
    text.iter().all(|b| (b' '..0x7f).contains(b) || *b == b'\t')
}

/// `setHeader(name, value)` of a plain field that is new: kept beside the
/// response, which stays without native state. The response's address after
/// that; `None`, having changed nothing, otherwise.
pub(crate) fn set_header(handle: i64, name: f64, header: f64) -> Option<i64> {
    if !unsafe { js_doe_send_lean() } {
        return None;
    }
    let state = state(handle)?;
    let (fields, true) = fields(handle) else {
        return None;
    };
    let count = pairs(state);
    if !fields[Field::Header as usize].is_null()
        || is_true(fields[Field::Finished as usize])
        || count as usize >= MAX_FIELDS
    {
        return None;
    }
    let (mut k, mut v, mut other) = (
        [0; perry_ffi::SHORT_STRING_MAX_LEN],
        [0; perry_ffi::SHORT_STRING_MAX_LEN],
        [0; perry_ffi::SHORT_STRING_MAX_LEN],
    );
    let plain = JsValue::from_bits(header.to_bits());
    let key = text(JsValue::from_bits(name.to_bits()), &mut k)?;
    if key.is_empty()
        || key[0].is_ascii_digit()
        || !key.iter().all(|b| is_token(*b))
        || [
            &b"connection"[..],
            b"keep-alive",
            b"transfer-encoding",
            b"trailer",
        ]
        .iter()
        .any(|special| key.eq_ignore_ascii_case(special))
        || integer(plain).is_none() && !text(plain, &mut v).is_some_and(is_plain_value)
        || (0..count).any(|i| {
            text(pair_slot(state, 2 * i), &mut other).is_none_or(|n| n.eq_ignore_ascii_case(key))
        })
    {
        return None;
    }
    let scope = TransientRootScope::enter();
    let owner = scope.root_addr(handle);
    let header = scope.root_nanbox(header);
    // Growth may replace the array; the response's edge is kept current.
    let push = |entry: f64| {
        let old = heap::existing_state(owner.get());
        let array = (old.to_bits() & PTR_MASK) as *mut perry_ffi::ArrayHeader;
        let new = unsafe { perry_ffi::js_array_push(array, JsValue::from_bits(entry.to_bits())) };
        if new != array {
            let new = f64::from_bits(JsValue::from_object_ptr(new.cast::<u8>()).bits());
            heap::store_state(owner.get(), new);
        }
    };
    push(name);
    push(header.get());
    Some(owner.get())
}

/// node's `_implicitHeader` for a body of `len` bytes, with the headers
/// [`set_header`] kept: the response's address after it, its head committed.
/// `None`, having changed nothing, otherwise.
fn implicit_head(handle: i64, len: u64) -> Option<i64> {
    if len == 0 || !unsafe { js_doe_send_lean() } {
        return None;
    }
    let scope = TransientRootScope::enter();
    let owner = scope.root_addr(handle);
    // node calls `this.writeHead`, which a program may have replaced.
    let name = b"writeHead";
    let method =
        unsafe { js_get_property(value(owner.get()), name.as_ptr() as i64, name.len() as i64) };
    if !unsafe { super::response_methods::is_intrinsic_write_head(method) } {
        return None;
    }
    let state = state(owner.get())?;
    let (fields, true) = fields(owner.get()) else {
        return None;
    };
    // A response that was given no status has the prototype's 200.
    let status = match fields[Field::StatusCode as usize] {
        v if v.is_undefined() => 200.0,
        v if v.is_number() => v.to_number(),
        _ => return None,
    };
    let max = fields[Field::MaxRequests as usize];
    if !fields[Field::Header as usize].is_null()
        || is_true(fields[Field::Finished as usize])
        || is_true(fields[Field::StrictContentLength as usize])
        || !is_true(fields[Field::SendDate as usize])
        || !fields[Field::StatusMessage as usize].is_undefined()
        || !(max.is_undefined() || (max.is_number() && max.to_number() == 0.0))
        || !(200.0..1000.0).contains(&status)
        || status.fract() != 0.0
        || status == 204.0
        || status == 304.0
    {
        return None;
    }
    let code = status as u16;
    let message = super::response::status_text(code);
    let mut head = Vec::with_capacity(320);
    push_status_line(&mut head, code, message);
    let (mut declared, mut date) = (false, false);
    for i in 0..pairs(state) {
        let (mut k, mut v) = (
            [0; perry_ffi::SHORT_STRING_MAX_LEN],
            [0; perry_ffi::SHORT_STRING_MAX_LEN],
        );
        let name = text(pair_slot(state, 2 * i), &mut k)?;
        head.extend_from_slice(name);
        head.extend_from_slice(b": ");
        let entry = pair_slot(state, 2 * i + 1);
        let from = head.len();
        match integer(entry) {
            Some(n) => push_number(&mut head, n),
            None => head.extend_from_slice(text(entry, &mut v)?),
        }
        if name.eq_ignore_ascii_case(b"content-length") {
            let own = std::str::from_utf8(&head[from..]).ok()?;
            if !own.bytes().all(|b| b.is_ascii_digit()) || own.parse() != Ok(len) {
                return None;
            }
            declared = true;
        }
        date |= name.eq_ignore_ascii_case(b"date");
        head.extend_from_slice(b"\r\n");
    }
    let seq = state_slot(state, Key::Seq).to_number() as u64;
    let socket = f64::from_bits(state_slot(state, Key::Socket).bits());
    if turnloop_serve::body_arrives(socket) {
        return None;
    }
    let (_socket, timeout) = turnloop_serve::commit_sized_head(socket, seq, len)?;
    push_own_fields(&mut head, !date, timeout, (!declared).then_some(len));
    store_head(owner.get(), code, message, &head);
    Some(owner.get())
}

fn push_status_line(head: &mut Vec<u8>, code: u16, message: &str) {
    head.extend_from_slice(b"HTTP/1.1 ");
    push_number(head, code as u64);
    head.push(b' ');
    head.extend_from_slice(message.as_bytes());
    head.extend_from_slice(b"\r\n");
}

/// The fields node adds itself, in its order, and the end of the head.
fn push_own_fields(head: &mut Vec<u8>, date: bool, timeout: f64, length: Option<u64>) {
    if date {
        head.extend_from_slice(b"Date: ");
        head.extend_from_slice(httpdate::fmt_http_date(std::time::SystemTime::now()).as_bytes());
        head.extend_from_slice(b"\r\n");
    }
    head.extend_from_slice(b"Connection: keep-alive\r\n");
    if timeout > 0.0 {
        head.extend_from_slice(b"Keep-Alive: timeout=");
        push_number(head, (timeout / 1000.0) as u64);
        head.extend_from_slice(b"\r\n");
    }
    if let Some(length) = length {
        head.extend_from_slice(b"Content-Length: ");
        push_number(head, length);
        head.extend_from_slice(b"\r\n");
    }
    head.extend_from_slice(b"\r\n");
}

/// `statusMessage`, `statusCode` and `_header`. `head` is ASCII.
fn store_head(handle: i64, code: u16, message: &str, head: &[u8]) {
    let scope = TransientRootScope::enter();
    let owner = scope.root_addr(handle);
    // SAFETY: the callers wrote only ASCII.
    let head = unsafe { std::str::from_utf8_unchecked(head) };
    let string = |s: &str| {
        f64::from_bits(JsValue::from_string_ptr(perry_ffi::alloc_string(s).as_raw()).bits())
    };
    let message = scope.root_nanbox(string(message));
    let head = scope.root_nanbox(string(head));
    unsafe {
        js_node_http_response_set_status(value(owner.get()), f64::from(code), message.get());
        js_node_http_response_store_header(value(owner.get()), head.get());
    }
}

/// `writeHead(status, headers)` of a head whose length the program declares,
/// on a connection that stays open: the response's address after the head's
/// allocations. `None`, having changed nothing, otherwise.
pub(crate) fn write_head(handle: i64, status: f64, arg2: i64, arg3: i64) -> Option<i64> {
    let state = state(handle)?;
    let (fields, true) = fields(handle) else {
        return None;
    };
    let (headers, extra) = (
        JsValue::from_bits(arg2 as u64),
        JsValue::from_bits(arg3 as u64),
    );
    let max = fields[Field::MaxRequests as usize];
    if !fields[Field::Header as usize].is_null()
        || is_true(fields[Field::StrictContentLength as usize])
        || !is_true(fields[Field::SendDate as usize])
        || !(max.is_undefined() || (max.is_number() && max.to_number() == 0.0))
        || !(200.0..1000.0).contains(&status)
        || status.fract() != 0.0
        || status == 204.0
        || status == 304.0
        || !headers.is_pointer()
        || !extra.is_undefined()
        // Headers `setHeader` kept are merged on the general path.
        || pairs(state) != 0
    {
        return None;
    }
    let code = status as u16;
    let mut pairs = [0u64; 2 * MAX_FIELDS];
    let count = unsafe {
        js_node_http_plain_fields(
            f64::from_bits(headers.bits()),
            pairs.as_mut_ptr(),
            MAX_FIELDS as u32,
        )
    };
    if count <= 0 {
        return None;
    }
    let mut head = Vec::with_capacity(320);
    let (mut k, mut v) = (
        [0; perry_ffi::SHORT_STRING_MAX_LEN],
        [0; perry_ffi::SHORT_STRING_MAX_LEN],
    );
    let message = match fields[Field::StatusMessage as usize] {
        m if m.is_undefined() => super::response::status_text(code),
        _ => return None,
    };
    push_status_line(&mut head, code, message);
    let (mut length, mut date) = (None, false);
    for pair in pairs[..2 * count as usize].as_chunks::<2>().0 {
        let name = text(JsValue::from_bits(pair[0]), &mut k)?;
        let value = JsValue::from_bits(pair[1]);
        if value.is_number() && name.eq_ignore_ascii_case(b"content-length") {
            // Only safe integers have the same decimal spelling in both paths.
            let n = value.to_number();
            if !(0.0..=9_007_199_254_740_991.0).contains(&n) || n.fract() != 0.0 {
                return None;
            }
            let n = n as u64;
            if length.replace(n).is_some() {
                return None;
            }
            head.extend_from_slice(name);
            head.extend_from_slice(b": ");
            push_number(&mut head, n);
            head.extend_from_slice(b"\r\n");
            continue;
        }
        let text = text(value, &mut v)?;
        if name.is_empty()
            || name[0].is_ascii_digit()
            || !name.iter().all(|b| is_token(*b))
            || !text.iter().all(|b| (b' '..0x7f).contains(b) || *b == b'\t')
        {
            return None;
        }
        match name.len() {
            14 if name.eq_ignore_ascii_case(b"content-length") => {
                let n = std::str::from_utf8(text)
                    .ok()
                    .and_then(|t| t.parse().ok())?;
                if length.replace(n).is_some() {
                    return None;
                }
            }
            4 if name.eq_ignore_ascii_case(b"date") => date = true,
            10 if name.eq_ignore_ascii_case(b"connection")
                || name.eq_ignore_ascii_case(b"keep-alive") =>
            {
                return None;
            }
            17 if name.eq_ignore_ascii_case(b"transfer-encoding") => return None,
            7 if name.eq_ignore_ascii_case(b"trailer") => return None,
            _ => {}
        }
        head.extend_from_slice(name);
        head.extend_from_slice(b": ");
        head.extend_from_slice(text);
        head.extend_from_slice(b"\r\n");
    }
    let length = length?;
    let scope = TransientRootScope::enter();
    let owner = scope.root_addr(handle);
    let seq = state_slot(state, Key::Seq).to_number() as u64;
    let socket_value = f64::from_bits(state_slot(state, Key::Socket).bits());
    let (_socket, timeout) = turnloop_serve::commit_sized_head(socket_value, seq, length)?;
    push_own_fields(&mut head, !date, timeout, None);
    store_head(owner.get(), code, message, &head);
    Some(owner.get())
}

fn is_token(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)
}

fn push_number(out: &mut Vec<u8>, mut n: u64) {
    let mut digits = [0u8; 20];
    let mut at = digits.len();
    loop {
        at -= 1;
        digits[at] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    out.extend_from_slice(&digits[at..]);
}

/// The body of an answer: text, or bytes that stay where they are.
enum Body {
    Text(perry_ffi::TransientRootedNanbox),
    Bytes(perry_ffi::bytes::Pinned),
}

/// `end(body, encoding, callback)` of a response whose head [`write_head`]
/// committed and whose body has the declared length. False, having changed
/// nothing, otherwise. It comes before the general path's checks of the
/// chunk, which work on the native state: it takes only what passes them.
pub(crate) fn end(handle: i64, chunk: f64, encoding: f64, callback: i64) -> bool {
    let Some(state) = state(handle) else {
        return false;
    };
    let (fields, true) = fields(handle) else {
        return false;
    };
    let body = JsValue::from_bits(chunk.to_bits());
    if is_true(fields[Field::Finished as usize])
        || !state_slot(state, Key::WriteCallbacks).is_undefined()
        || body.is_any_string() && !super::response::is_utf8(encoding)
    {
        return false;
    }
    let scope = TransientRootScope::enter();
    let owner = scope.root_addr(handle);
    let callback = scope.root_addr(callback);
    if fields[Field::Header as usize].is_null() {
        // No head yet: commit node's implicit one for exactly this body, then
        // send it as one that `writeHead` committed.
        let chunk = scope.root_nanbox(chunk);
        let mut short = [0; perry_ffi::SHORT_STRING_MAX_LEN];
        let len = if body.is_any_string() {
            text(body, &mut short).map(<[u8]>::len)
        } else if is_bytes(chunk.get()) {
            perry_ffi::bytes::pin(JsValue::from_bits(chunk.get().to_bits())).map(|b| b.len())
        } else {
            None
        };
        return len
            .and_then(|len| implicit_head(owner.get(), len as u64))
            .is_some_and(|handle| end(handle, chunk.get(), encoding, callback.get()));
    }
    if !fields[Field::Header as usize].is_string() {
        return false;
    }
    let seq = state_slot(state, Key::Seq).to_number() as u64;
    let req = (fields[Field::Req as usize].bits() & PTR_MASK) as i64;
    let socket_value = f64::from_bits(state_slot(state, Key::Socket).bits());
    let Some((socket, committed_length)) = turnloop_serve::committed_length(socket_value, seq)
    else {
        return false;
    };
    let mut short = [0; perry_ffi::SHORT_STRING_MAX_LEN];
    let (body, len) = if body.is_any_string() {
        let Some(len) = text(body, &mut short).map(<[u8]>::len) else {
            return false;
        };
        (Body::Text(scope.root_nanbox(chunk)), len)
    } else if is_bytes(chunk) {
        let Some(bytes) = perry_ffi::bytes::pin(body) else {
            return false;
        };
        let len = bytes.len();
        (Body::Bytes(bytes), len)
    } else {
        return false;
    };
    // The long way refuses such a body when `strictContentLength` is set.
    if committed_length != len as u64 {
        return false;
    }
    let head = scope.root_nanbox(f64::from_bits(fields[Field::Header as usize].bits()));
    super::request::mark_connection_written(req);
    unsafe { js_node_http_response_mark_ended(value(owner.get())) };
    turnloop_serve::send_committed(
        &socket,
        seq,
        committed_length,
        &mut || super::response_end::lean_flush_callback(value(owner.get()), callback.get()),
        &mut |send| {
            // The callback above may have moved the strings: they are read now,
            // and nothing allocates on the heap before the socket has them.
            let (head, chunk) = (
                JsValue::from_bits(head.get().to_bits()),
                match &body {
                    Body::Text(text) => JsValue::from_bits(text.get().to_bits()),
                    Body::Bytes(_) => JsValue::UNDEFINED,
                },
            );
            let mut unused = [0; perry_ffi::SHORT_STRING_MAX_LEN];
            let head = text(head, &mut unused).unwrap_or_default();
            let body = match &body {
                Body::Text(_) => text(chunk, &mut short).unwrap_or_default(),
                // SAFETY: pinned until `body` is dropped; no program runs before.
                Body::Bytes(bytes) if !bytes.is_empty() => unsafe {
                    std::slice::from_raw_parts(bytes.as_ptr(), bytes.len())
                },
                Body::Bytes(_) => &[],
            };
            let len = head.len() + body.len();
            let mut inline = [0u8; 512];
            if len <= inline.len() {
                let packet = &mut inline[..len];
                packet[..head.len()].copy_from_slice(head);
                packet[head.len()..].copy_from_slice(body);
                send(&[], packet)
            } else {
                send(head, body)
            }
        },
    );
    true
}

/// A `Buffer` or another `Uint8Array`, which is what a body may be besides text.
fn is_bytes(chunk: f64) -> bool {
    unsafe extern "C" {
        fn js_util_types_is_uint8_array(value: f64) -> f64;
    }
    is_true(JsValue::from_bits(
        unsafe { js_util_types_is_uint8_array(chunk) }.to_bits(),
    )) && !crate::client_incoming_emitter::is_key(chunk)
}

/// Give the response the native state the general path works on, read from
/// its object.
#[cold]
pub(crate) fn materialize(handle: i64) {
    let Some(state) = state(handle) else {
        return;
    };
    let (fields, _) = fields(handle);
    let mut native = ResponseState::new();
    let seq = state_slot(state, Key::Seq).to_number() as u64;
    let socket = f64::from_bits(state_slot(state, Key::Socket).bits());
    native.turnloop = (!connection_gone(state))
        .then(|| super::response::response_route(socket, seq))
        .flatten()
        .or(Some((
            super::turnloop_route::ResponseConnection::Closed,
            seq,
        )));
    let code = fields[Field::StatusCode as usize];
    if code.is_number() && code.to_number() > 0.0 {
        native.status_code = code.to_number() as u16;
    }
    native.status_message = fields[Field::StatusMessage as usize].to_owned_string();
    native.send_date = is_true(fields[Field::SendDate as usize]);
    native.strict_content_length = is_true(fields[Field::StrictContentLength as usize]);
    if let Some(head) = fields[Field::Header as usize].to_owned_string() {
        native.header_committed = true;
        // The status line is the committed one: the fields may have been
        // written since.
        let line = head.split("\r\n").next().unwrap_or_default();
        let mut parts = line.splitn(3, ' ').skip(1);
        if let Some(code) = parts.next().and_then(|code| code.parse().ok()) {
            native.status_code = code;
            native.status_message = parts.next().map(str::to_string);
        }
        native.committed_headers = Some(
            head.split("\r\n")
                .skip(1)
                .filter_map(|line| line.split_once(": "))
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
        );
    }
    let names = (0..pairs(state)).map(|i| pair_slot(state, 2 * i).to_owned_string());
    let names: Vec<String> = names.map(Option::unwrap_or_default).collect();
    if !names.is_empty() {
        // The general path keeps the names itself and only the values here.
        let array = (state.to_bits() & PTR_MASK) as *mut perry_ffi::ArrayHeader;
        let count = names.len() as u32;
        unsafe {
            for i in 0..count {
                let value = pair_slot(state, 2 * i + 1);
                perry_ffi::js_array_set(array, heap::HEADER_VALUES_START + i, value);
            }
            for _ in 0..count {
                js_array_pop_f64(array);
            }
        }
        native.header_fields = Some(super::response::header_values::HeaderFields::of(&names));
    }
    let ended = is_true(fields[Field::Finished as usize]);
    native.headers_sent = ended;
    native.writable_ended = ended;
    native.writable_finished = ended;
    super::request_payload::holding_collection(|| {
        heap::attach_state(handle, native);
    });
}
