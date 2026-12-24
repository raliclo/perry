//! Outgoing header directory and values. The dense native directory addresses
//! slots in the response's existing traced private state. On payload release its names move
//! into the private JS state alongside those same values.
use super::super::response_payload::{self as heap, Key};
use super::super::types::{read_string_header, TAG_TRUE, TAG_UNDEFINED};
use super::{
    is_legacy_response_handle, response_state, response_state_mut, ResponseState, ServerResponse,
};
use perry_ffi::{
    alloc_string, get_handle, get_handle_mut, ArrayHeader, JsValue, ObjectHeader, StringHeader,
    TransientRootScope,
};
use std::collections::HashMap;

unsafe extern "C" {
    fn perry_doe_bits() -> u32;
}
/// Experiment factor `httpbase`: one string per header name, and one snapshot
/// for the wire and `_header`.
pub(crate) fn lean_headers() -> bool {
    // SAFETY: reads the process-wide switches.
    unsafe { perry_doe_bits() & (1 << 2) != 0 }
}

/// Up to this many lean names are searched in place; more get the index.
const SCANNED_NAMES: usize = 16;

#[derive(Clone)]
struct HeaderName {
    /// Empty for a lean name, whose lowercase form is derived.
    lower: String,
    original: String,
}
impl HeaderName {
    fn lower(&self) -> std::borrow::Cow<'_, str> {
        if self.lower.is_empty() {
            self.original.to_ascii_lowercase().into()
        } else {
            self.lower.as_str().into()
        }
    }
}
#[derive(Default)]
pub(crate) struct HeaderFields {
    entries: Vec<HeaderName>,
    /// Empty while the names are few and lean: then `entries` is searched.
    positions: HashMap<String, u32>,
    /// The heap bytes of the name strings (`entries`' two names and the
    /// `positions` key of each), kept as they change so the response's
    /// retained-byte report is O(1) per `setHeader`, not a walk.
    name_bytes: usize,
}
impl HeaderFields {
    pub(crate) fn retained_bytes(&self) -> usize {
        self.entries.capacity() * std::mem::size_of::<HeaderName>()
            + self.positions.capacity() * std::mem::size_of::<(String, u32)>()
            + self.name_bytes
    }
    /// The slot of a lowercase name.
    fn position(&self, lower: &str) -> Option<u32> {
        if self.positions.is_empty() {
            self.entries
                .iter()
                .position(|e| e.original.eq_ignore_ascii_case(lower))
                .map(|i| i as u32)
        } else {
            self.positions.get(lower).copied()
        }
    }
    fn push_lean(&mut self, original: &str, slot: u32) {
        if self.entries.capacity() == 0 {
            self.entries.reserve(8);
        }
        let original = original.to_string();
        self.name_bytes += original.capacity();
        self.entries.push(HeaderName {
            lower: String::new(),
            original,
        });
        if !self.positions.is_empty() {
            self.index(slot);
        } else if self.entries.len() > SCANNED_NAMES {
            (0..self.entries.len() as u32).for_each(|slot| self.index(slot));
        }
    }
    fn index(&mut self, slot: u32) {
        let key = self.entries[slot as usize].lower().into_owned();
        self.name_bytes += key.capacity();
        self.positions.insert(key, slot);
    }
    fn push(&mut self, lower: String, original: String, slot: u32) {
        let key = lower.clone();
        self.name_bytes += key.capacity() + lower.capacity() + original.capacity();
        self.positions.insert(key, slot);
        self.entries.push(HeaderName { lower, original });
    }
    /// Keep the casing of the latest `setHeader` (node keeps the last name).
    fn set_original(&mut self, slot: u32, name: &str) {
        let entry = &mut self.entries[slot as usize];
        if entry.original != name {
            self.name_bytes -= entry.original.capacity();
            entry.original = name.to_string();
            self.name_bytes += entry.original.capacity();
        }
    }
    fn remove(&mut self, index: u32) {
        let removed = self.entries.remove(index as usize);
        if let Some((key, _)) = self.positions.remove_entry(removed.lower().as_ref()) {
            self.name_bytes -= key.capacity();
        }
        self.name_bytes -= removed.lower.capacity() + removed.original.capacity();
        if self.positions.is_empty() {
            return;
        }
        for (i, name) in self.entries.iter().enumerate().skip(index as usize) {
            *self.positions.get_mut(name.lower().as_ref()).unwrap() = i as u32;
        }
    }
}
unsafe extern "C" {
    fn js_object_alloc_null_proto_entries(
        keys: *const *const u8,
        lengths: *const usize,
        values: *const f64,
        count: u32,
    ) -> *mut ObjectHeader;
    fn js_object_alloc_null_proto(class_id: u32, fields: u32) -> *mut ObjectHeader;
    fn js_object_get_field_by_name(obj: *const ObjectHeader, key: *const StringHeader) -> JsValue;
    fn js_array_is_array(value: f64) -> f64;
    fn js_object_keys_value(value: f64) -> *mut ArrayHeader;
    fn js_jsvalue_to_string(value: f64) -> *mut StringHeader;
    fn js_array_pop_f64(arr: *mut ArrayHeader) -> f64;
}
fn boxed<T>(p: *mut T) -> f64 {
    f64::from_bits(JsValue::from_object_ptr(p).bits())
}
fn undef() -> f64 {
    f64::from_bits(TAG_UNDEFINED)
}
fn ptr<T>(v: f64) -> *mut T {
    JsValue::from_bits(v.to_bits()).as_pointer::<T>()
}
pub(crate) fn is_array(v: f64) -> bool {
    unsafe { js_array_is_array(v).to_bits() == TAG_TRUE }
}
pub(crate) fn string(v: f64) -> String {
    if let Some(s) = JsValue::from_bits(v.to_bits()).to_owned_string() {
        return s;
    }
    unsafe { read_string_header(js_jsvalue_to_string(v)).unwrap_or_default() }
}
fn string_value(s: &str) -> f64 {
    f64::from_bits(JsValue::from_string_ptr(alloc_string(s).as_raw()).bits())
}
pub(crate) fn array_get(v: f64, i: u32) -> f64 {
    unsafe { f64::from_bits(perry_ffi::js_array_get(ptr(v), i).bits()) }
}
pub(crate) fn array_len(v: f64) -> u32 {
    unsafe { perry_ffi::js_array_length(ptr(v)) }
}
fn array(values: &[f64]) -> f64 {
    if values.is_empty() {
        return boxed(unsafe { perry_ffi::js_array_alloc(0) });
    }
    let scope = TransientRootScope::enter();
    let values: Vec<_> = values.iter().map(|v| scope.root_nanbox(*v)).collect();
    let mut a = scope.root_nanbox(boxed(unsafe {
        perry_ffi::js_array_alloc(values.len() as u32)
    }));
    for v in values {
        unsafe {
            a = scope.root_nanbox(boxed(perry_ffi::js_array_push(
                ptr(a.get()),
                JsValue::from_bits(v.get().to_bits()),
            )));
        }
    }
    a.get()
}
fn object() -> f64 {
    boxed(unsafe { js_object_alloc_null_proto(0, 0) })
}
pub(crate) fn names(obj: f64) -> f64 {
    boxed(unsafe { js_object_keys_value(obj) })
}

/// This copies only slots/names from state before any allocating operation.
/// Private state and value-array reads do not invoke JS or allocate.
fn data(handle: i64) -> (Option<&'static ResponseState>, f64) {
    if is_legacy_response_handle(handle) {
        get_handle::<ServerResponse>(handle)
            .map_or((None, undef()), |r| (Some(&r.state), r.header_values))
    } else {
        let state = unsafe { heap::state(handle) }.map(|s| &*s);
        (state, heap::existing_state(handle))
    }
}
pub(crate) fn records(handle: i64) -> f64 {
    if is_legacy_response_handle(handle) {
        get_handle::<ServerResponse>(handle).map_or(undef(), |r| r.header_values)
    } else {
        heap::existing_state(handle)
    }
}
fn closed_names(handle: i64) -> f64 {
    if is_legacy_response_handle(handle) {
        undef()
    } else {
        heap::get_existing(handle, Key::HeaderNames)
    }
}
fn offset(handle: i64) -> u32 {
    if is_legacy_response_handle(handle) {
        0
    } else {
        heap::HEADER_VALUES_START
    }
}
fn store_records(handle: i64, values: f64) {
    if is_legacy_response_handle(handle) {
        super::super::ensure_gc_scanner_registered();
        if let Some(r) = get_handle_mut::<ServerResponse>(handle) {
            r.header_values = values;
        }
    } else {
        heap::store_state(handle, values);
    }
}
/// Growth may replace an ArrayHeader; keep the owner's direct edge current.
fn push_record(
    owner: perry_ffi::TransientRootedAddr,
    values: perry_ffi::TransientRootedNanbox,
    value: perry_ffi::TransientRootedNanbox,
) {
    let updated = boxed(unsafe {
        perry_ffi::js_array_push(ptr(values.get()), JsValue::from_bits(value.get().to_bits()))
    });
    if updated.to_bits() != values.get().to_bits() {
        store_records(owner.get(), updated);
    }
}
fn closed_position(names: f64, lower: &str) -> Option<u32> {
    if names.to_bits() == TAG_UNDEFINED {
        return None;
    }
    (0..array_len(names)).find(|i| {
        JsValue::from_bits(array_get(names, *i).to_bits())
            .to_owned_string()
            .as_deref()
            == Some(lower)
    })
}
pub(crate) fn set(handle: i64, name: &str, value: f64) {
    let scope = TransientRootScope::enter();
    let owner = scope.root_addr(handle);
    let value = scope.root_nanbox(value);
    // The lowercase name on the stack for the lookup; a `String` only for
    // a new name.
    let mut buf = [0u8; 64];
    let lower_owned;
    let lower: &str = if name.len() <= buf.len() {
        let b = &mut buf[..name.len()];
        b.copy_from_slice(name.as_bytes());
        b.make_ascii_lowercase();
        // SAFETY: ASCII lowercasing keeps valid UTF-8 valid.
        unsafe { std::str::from_utf8_unchecked(b) }
    } else {
        lower_owned = name.to_ascii_lowercase();
        &lower_owned
    };
    let (state, old) = data(owner.get());
    let open_slot = state.map(|s| s.header_fields.as_ref().and_then(|f| f.position(lower)));
    let start = offset(owner.get());
    let values = scope.root_nanbox(if old.to_bits() == TAG_UNDEFINED {
        if is_legacy_response_handle(owner.get()) {
            array(&[])
        } else {
            heap::js_state(owner.get())
        }
    } else {
        old
    });
    if old.to_bits() == TAG_UNDEFINED && is_legacy_response_handle(owner.get()) {
        store_records(owner.get(), values.get());
    }
    if let Some(slot) = open_slot {
        if let Some(slot) = slot {
            unsafe {
                perry_ffi::js_array_set(
                    ptr(values.get()),
                    start + slot,
                    JsValue::from_bits(value.get().to_bits()),
                );
            }
            if let Some(state) = response_state_mut(owner.get()) {
                state
                    .header_fields
                    .as_mut()
                    .unwrap()
                    .set_original(slot, name);
            }
        } else {
            let slot = array_len(values.get()) - start;
            push_record(owner, values, value);
            if let Some(state) = response_state_mut(owner.get()) {
                let fields = state
                    .header_fields
                    .get_or_insert_with(HeaderFields::default);
                if lean_headers() {
                    fields.push_lean(name, slot);
                } else {
                    fields.push(lower.to_string(), name.to_string(), slot);
                }
            }
        }
        heap::restate(owner.get());
    } else {
        let old_names = closed_names(owner.get());
        let names = scope.root_nanbox(if old_names.to_bits() == TAG_UNDEFINED {
            array(&[])
        } else {
            old_names
        });
        if old_names.to_bits() == TAG_UNDEFINED {
            heap::set(owner.get(), Key::HeaderNames, names.get());
        }
        if let Some(slot) = closed_position(names.get(), lower) {
            unsafe {
                perry_ffi::js_array_set(
                    ptr(values.get()),
                    start + slot,
                    JsValue::from_bits(value.get().to_bits()),
                );
            }
        } else {
            let key = scope.root_nanbox(string_value(lower));
            let updated = boxed(unsafe {
                perry_ffi::js_array_push(ptr(names.get()), JsValue::from_bits(key.get().to_bits()))
            });
            if updated.to_bits() != names.get().to_bits() {
                heap::set(owner.get(), Key::HeaderNames, updated);
            }
            push_record(owner, values, value);
        }
    }
}
pub(crate) fn lookup(handle: i64, name: &str) -> f64 {
    let (state, values) = data(handle);
    let slot = match state {
        Some(s) => s.header_fields.as_ref().and_then(|f| f.position(name)),
        None => closed_position(closed_names(handle), name),
    };
    slot.map_or(undef(), |i| array_get(values, offset(handle) + i))
}
pub(crate) fn has(handle: i64, name: &str) -> bool {
    if let Some(s) = response_state(handle) {
        s.header_fields
            .as_ref()
            .is_some_and(|f| f.position(name).is_some())
    } else {
        closed_position(closed_names(handle), name).is_some()
    }
}
fn erase(array: f64, index: u32) {
    let scope = TransientRootScope::enter();
    let a = scope.root_nanbox(array);
    for i in index..array_len(a.get()).saturating_sub(1) {
        let value = scope.root_nanbox(array_get(a.get(), i + 1));
        unsafe {
            perry_ffi::js_array_set(ptr(a.get()), i, JsValue::from_bits(value.get().to_bits()));
        }
    }
    unsafe {
        js_array_pop_f64(ptr(a.get()));
    }
}
pub(crate) fn remove(handle: i64, name: &str) {
    let scope = TransientRootScope::enter();
    let owner = scope.root_addr(handle);
    let (state, values) = data(owner.get());
    let open = state.map(|s| s.header_fields.as_ref().and_then(|f| f.position(name)));
    let values = scope.root_nanbox(values);
    if let Some(slot) = open {
        if let Some(i) = slot {
            erase(values.get(), offset(owner.get()) + i);
            if let Some(s) = response_state_mut(owner.get()) {
                s.header_fields.as_mut().unwrap().remove(i);
            }
            heap::restate(owner.get());
        }
    } else {
        let names = scope.root_nanbox(closed_names(owner.get()));
        if let Some(i) = closed_position(names.get(), name) {
            erase(values.get(), offset(owner.get()) + i);
            erase(names.get(), i);
        }
    }
}
pub(crate) fn append(handle: i64, name: &str, value: f64) {
    let scope = TransientRootScope::enter();
    let owner = scope.root_addr(handle);
    let value = scope.root_nanbox(value);
    let lower = name.to_ascii_lowercase();
    let old = scope.root_nanbox(lookup(owner.get(), &lower));
    if old.get().to_bits() == TAG_UNDEFINED {
        set(owner.get(), name, value.get());
        return;
    }
    let target = if is_array(old.get()) {
        old.get()
    } else {
        let spelling = response_state(owner.get())
            .and_then(|s| {
                s.header_fields.as_ref().and_then(|f| {
                    f.position(&lower)
                        .map(|i| f.entries[i as usize].original.clone())
                })
            })
            .unwrap_or_else(|| name.to_string());
        let a = scope.root_nanbox(array(&[old.get()]));
        set(owner.get(), &spelling, a.get());
        a.get()
    };
    let initial_target = scope.root_nanbox(target);
    let mut target = initial_target;
    if is_array(value.get()) {
        let len = array_len(value.get());
        for i in 0..len {
            let item = scope.root_nanbox(array_get(value.get(), i));
            target = scope.root_nanbox(boxed(unsafe {
                perry_ffi::js_array_push(
                    ptr(target.get()),
                    JsValue::from_bits(item.get().to_bits()),
                )
            }));
        }
    } else {
        target = scope.root_nanbox(boxed(unsafe {
            perry_ffi::js_array_push(ptr(target.get()), JsValue::from_bits(value.get().to_bits()))
        }));
    }
    if target.get().to_bits() != initial_target.get().to_bits() {
        let spelling = response_state(owner.get())
            .and_then(|s| {
                s.header_fields.as_ref().and_then(|f| {
                    f.position(&lower)
                        .map(|i| f.entries[i as usize].original.clone())
                })
            })
            .unwrap_or_else(|| name.to_string());
        set(owner.get(), &spelling, target.get());
    }
}
fn key_array(names: &[String]) -> f64 {
    let scope = TransientRootScope::enter();
    let mut keys = scope.root_nanbox(array(&[]));
    for name in names {
        let key = scope.root_nanbox(string_value(name));
        unsafe {
            keys = scope.root_nanbox(boxed(perry_ffi::js_array_push(
                ptr(keys.get()),
                JsValue::from_bits(key.get().to_bits()),
            )));
        }
    }
    keys.get()
}
fn lower_names(handle: i64) -> Vec<String> {
    if let Some(s) = response_state(handle) {
        return s
            .header_fields
            .as_ref()
            .map(|f| f.entries.iter().map(|e| e.lower().into_owned()).collect())
            .unwrap_or_default();
    }
    let keys = closed_names(handle);
    if keys.to_bits() == TAG_UNDEFINED {
        Vec::new()
    } else {
        (0..array_len(keys))
            .map(|i| {
                JsValue::from_bits(array_get(keys, i).to_bits())
                    .to_owned_string()
                    .unwrap()
            })
            .collect()
    }
}
pub(crate) fn get_headers(handle: i64) -> f64 {
    let scope = TransientRootScope::enter();
    let owner = scope.root_addr(handle);
    let names = lower_names(owner.get());
    if names.is_empty() {
        return object();
    }
    let values = records(owner.get());
    let start = offset(owner.get());
    let keys: Vec<_> = names.iter().map(|n| n.as_ptr()).collect();
    let lengths: Vec<_> = names.iter().map(String::len).collect();
    let fields: Vec<_> = (0..names.len() as u32)
        .map(|i| array_get(values, start + i))
        .collect();
    // No GC allocation occurs while gathering these native spans and bits.
    // The runtime's callback-free birth retains them under its construction
    // guard, then publishes the whole final layout once.
    boxed(unsafe {
        js_object_alloc_null_proto_entries(
            keys.as_ptr(),
            lengths.as_ptr(),
            fields.as_ptr(),
            fields.len() as u32,
        )
    })
}
fn array_index(name: &str) -> Option<u32> {
    if name.is_empty()
        || !name.bytes().all(|b| b.is_ascii_digit())
        || (name.len() > 1 && name.starts_with('0'))
    {
        return None;
    }
    name.parse::<u32>().ok().filter(|i| *i != u32::MAX)
}
pub(crate) fn get_names(handle: i64) -> f64 {
    let mut names = lower_names(handle);
    names.sort_by(|a, b| match (array_index(a), array_index(b)) {
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
    key_array(&names)
}
/// Native metadata is released; names now become part of the owned JS state.
/// The value array itself, and every original value in it, stay in place.
pub(crate) fn close_headers(handle: i64) {
    if !response_state(handle).is_some_and(|s| s.header_fields.is_some()) {
        return;
    }
    let scope = TransientRootScope::enter();
    let owner = scope.root_addr(handle);
    let names = lower_names(owner.get());
    let keys = key_array(&names);
    heap::set(owner.get(), Key::HeaderNames, keys);
}

/// End consumes the committed wire artifact. Original JS values remain on
/// the response, independently of this transport-owned representation.
pub(crate) fn take_wire_headers(handle: i64) -> Vec<(String, String)> {
    if let Some(headers) = response_state_mut(handle).and_then(|s| s.committed_headers.take()) {
        headers
    } else {
        snapshot(handle)
    }
}

/// The text of a value that needs no program code and no collected memory.
fn plain_text(value: f64) -> Option<String> {
    let v = JsValue::from_bits(value.to_bits());
    if v.is_string() || v.is_short_string() {
        return v.to_owned_string();
    }
    let n = v.is_number().then(|| v.to_number())?;
    (n.fract() == 0.0 && n.abs() < 9e15).then(|| (n as i64).to_string())
}

/// [`snapshot`] of a response whose headers are all plain: read in place, as
/// nothing here allocates collected memory or calls the program. `None` for
/// any other, before anything was observed.
fn plain_snapshot(handle: i64) -> Option<Vec<(String, String)>> {
    let state = response_state(handle)?;
    let fields = state.header_fields.as_ref()?;
    if !state.native_headers.is_empty() || fields.entries.is_empty() {
        return None;
    }
    let (values, start) = (records(handle), offset(handle));
    let mut result = Vec::with_capacity(fields.entries.len() + 3);
    for (i, name) in fields.entries.iter().enumerate() {
        // An array-index name sorts before the others.
        if name
            .original
            .bytes()
            .next()
            .is_none_or(|b| b.is_ascii_digit())
        {
            return None;
        }
        let value = plain_text(array_get(values, start + i as u32))?;
        result.push((name.original.clone(), value));
    }
    if state.send_date && fields.position("date").is_none() {
        let now = httpdate::fmt_http_date(std::time::SystemTime::now());
        result.push(("Date".to_string(), now));
    }
    Some(result)
}

/// The `_header` text of a head whose wire fields are `headers`, before a
/// synthesized `Content-Length` (`length`) is appended to them. `None` when
/// it has to be rendered from the response again.
pub(crate) fn header_text(
    state: &ResponseState,
    headers: &mut Vec<(String, String)>,
    length: Option<&str>,
) -> Option<Vec<u8>> {
    // `native_headers` holds at most the synthesized length itself.
    if !lean_headers()
        || state.header_committed
        || state.committed_headers.is_some()
        || state.native_headers.len() != usize::from(length.is_some())
    {
        return None;
    }
    let Some(length) = length else {
        return super::super::response_end::render_fields(state, headers);
    };
    // In `_header` the length stands before the synthesized date.
    let dated = state.send_date
        && state
            .header_fields
            .as_ref()
            .is_none_or(|f| f.position("date").is_none());
    let at = headers.len() - usize::from(dated);
    headers.insert(at, ("Content-Length".into(), length.into()));
    let text = super::super::response_end::render_fields(state, headers);
    headers.remove(at);
    text
}

/// Render originals only when committing a head. No stringify/parse roundtrip:
/// array identity and changes made before writeHead are therefore observable.
pub(crate) fn snapshot(handle: i64) -> Vec<(String, String)> {
    if let Some(headers) = response_state(handle).and_then(|s| s.committed_headers.as_ref()) {
        return headers.clone();
    }
    if lean_headers() {
        if let Some(headers) = plain_snapshot(handle) {
            return headers;
        }
    }
    let scope = TransientRootScope::enter();
    let owner = scope.root_addr(handle);
    let mut native = response_state(owner.get())
        .map(|s| s.snapshot_headers())
        .unwrap_or_default();
    let entries = response_state(owner.get())
        .and_then(|s| s.header_fields.as_ref())
        .map(|f| {
            let name = |e: &HeaderName| HeaderName {
                lower: e.lower().into_owned(),
                original: e.original.clone(),
            };
            f.entries.iter().map(name).collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if entries.is_empty() {
        return native;
    }
    let values = scope.root_nanbox(records(owner.get()));
    let mut order: Vec<_> = entries.into_iter().enumerate().collect();
    order.sort_by(
        |(_, a), (_, b)| match (array_index(&a.lower), array_index(&b.lower)) {
            (Some(a), Some(b)) => a.cmp(&b),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        },
    );
    let mut result = Vec::new();
    for (index, name) in order {
        native.retain(|(n, _)| !n.eq_ignore_ascii_case(&name.lower));
        let value = scope.root_nanbox(array_get(values.get(), offset(owner.get()) + index as u32));
        render_value(&name.original, value.get(), &mut result);
    }
    result.extend(native);
    result
}
/// writeHead merges into a previously created outgoing map. With no map, node
/// renders its argument directly and getters continue to report no headers.
pub(crate) fn apply_write_head(handle: i64, headers: f64) -> Option<Vec<(String, String)>> {
    let scope = TransientRootScope::enter();
    let owner = scope.root_addr(handle);
    let headers = scope.root_nanbox(headers);
    let existing = response_state(owner.get()).map_or_else(
        || closed_names(owner.get()).to_bits() != TAG_UNDEFINED,
        |s| s.header_fields.is_some(),
    );
    let mut direct = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let pairs = if is_array(headers.get()) {
        None
    } else {
        Some(scope.root_nanbox(names(headers.get())))
    };
    let len = pairs.as_ref().map_or_else(
        || array_len(headers.get()) / 2,
        |keys| array_len(keys.get()),
    );
    for i in 0..len {
        let key = scope.root_nanbox(match &pairs {
            Some(keys) => array_get(keys.get(), i),
            None => array_get(headers.get(), 2 * i),
        });
        let key = scope.root_addr(unsafe { js_jsvalue_to_string(key.get()) } as i64);
        let name = read_string_header(key.get() as *mut StringHeader).unwrap_or_default();
        let v = match &pairs {
            Some(_) => unsafe {
                f64::from_bits(
                    js_object_get_field_by_name(ptr(headers.get()), key.get() as *mut StringHeader)
                        .bits(),
                )
            },
            None => array_get(headers.get(), 2 * i + 1),
        };
        let v = scope.root_nanbox(v);
        validate(&name, v.get());
        if !existing {
            render_value(&name, v.get(), &mut direct);
        } else if pairs.is_some() || seen.insert(name.to_ascii_lowercase()) {
            set(owner.get(), &name, v.get());
        } else {
            append(owner.get(), &name, v.get());
        }
    }
    if existing {
        None
    } else {
        let native = response_state(owner.get())
            .map(|s| s.snapshot_headers())
            .unwrap_or_default();
        for (name, value) in native {
            if !direct.iter().any(|(n, _)| n.eq_ignore_ascii_case(&name)) {
                direct.push((name, value));
            }
        }
        Some(direct)
    }
}
fn render_value(name: &str, value: f64, out: &mut Vec<(String, String)>) {
    let scope = TransientRootScope::enter();
    let value = scope.root_nanbox(value);
    if is_array(value.get()) {
        let len = array_len(value.get());
        if name.eq_ignore_ascii_case("cookie") && len > 1 {
            let values = (0..len)
                .map(|i| {
                    let v = array_get(value.get(), i);
                    let jsv = JsValue::from_bits(v.to_bits());
                    if jsv.is_null() || jsv.is_undefined() {
                        String::new()
                    } else {
                        string(v)
                    }
                })
                .collect::<Vec<_>>();
            out.push((name.to_string(), values.join("; ")));
        } else {
            for i in 0..len {
                out.push((name.to_string(), string(array_get(value.get(), i))));
            }
        }
    } else {
        out.push((name.to_string(), string(value.get())));
    }
}

pub(crate) fn validate(name: &str, value: f64) {
    if !super::http_is_valid_token(name) {
        perry_ffi::throw_with_code(
            &format!("Header name must be a valid HTTP token [\"{name}\"]"),
            "ERR_INVALID_HTTP_TOKEN",
            perry_ffi::ErrorKind::TypeError,
        );
    }
    if value.to_bits() == TAG_UNDEFINED {
        perry_ffi::throw_with_code(
            &format!("Invalid value \"undefined\" for header \"{name}\""),
            "ERR_HTTP_INVALID_HEADER_VALUE",
            perry_ffi::ErrorKind::TypeError,
        );
    }
    let v = JsValue::from_bits(value.to_bits());
    if v.is_number() || v.is_bool() || v.is_null() {
        return;
    }
    // A string is checked in place, on its own bytes; any other value
    // through its string form.
    let valid = if v.is_short_string() {
        let mut buf = [0u8; perry_ffi::SHORT_STRING_MAX_LEN];
        let len = v.short_string_to_buf(&mut buf).unwrap_or(0);
        header_value_bytes_valid(&buf[..len])
    } else if v.is_string() {
        // SAFETY: a STRING_TAG value carries a live `StringHeader`; nothing
        // allocates while its bytes are read.
        let handle =
            unsafe { perry_ffi::JsString::from_raw(v.as_string_ptr() as *mut StringHeader) };
        perry_ffi::read_bytes(handle).is_some_and(header_value_bytes_valid)
    } else {
        header_value_bytes_valid(string(value).as_bytes())
    };
    if !valid {
        perry_ffi::throw_with_code(
            &format!("Invalid character in header content [\"{name}\"]"),
            "ERR_INVALID_CHAR",
            perry_ffi::ErrorKind::TypeError,
        );
    }
}

/// node's `checkInvalidHeaderChar` on a value's UTF-8 bytes: every character
/// is a tab or in `' '..='\u{ff}'` except DEL. A character above U+00FF
/// (lead byte `0xC4` and up) or a malformed sequence (which the lossy
/// decoding renders U+FFFD) is invalid.
fn header_value_bytes_valid(bytes: &[u8]) -> bool {
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c < 0x80 {
            if (c < b' ' && c != b'\t') || c == 0x7f {
                return false;
            }
            i += 1;
        } else if (c == 0xc2 || c == 0xc3) && bytes.get(i + 1).is_some_and(|b| b & 0xc0 == 0x80) {
            i += 2;
        } else {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod header_value_bytes_tests {
    use super::header_value_bytes_valid as ok;

    #[test]
    fn matches_the_character_rule() {
        assert!(ok(b"text/plain; charset=utf-8\tx"));
        assert!(ok("caf\u{e9} \u{ff}".as_bytes()));
        assert!(!ok(b"a\nb"));
        assert!(!ok(b"a\x7fb"));
        assert!(!ok("\u{100}".as_bytes()));
        assert!(!ok("\u{20ac}".as_bytes()));
        assert!(!ok(b"\xc3"));
        assert!(!ok(b"\xc3a"));
        assert!(!ok(b"\x80"));
    }
}

#[cfg(test)]
mod header_fields_tests {
    use super::HeaderFields;

    fn check(f: &HeaderFields, names: &[String]) {
        assert_eq!(f.entries.len(), names.len());
        for (i, name) in names.iter().enumerate() {
            assert_eq!(f.entries[i].original, *name);
            assert_eq!(f.entries[i].lower(), name.to_ascii_lowercase());
            assert_eq!(f.position(&name.to_ascii_lowercase()), Some(i as u32));
        }
        assert_eq!(f.position("x-absent"), None);
        let bytes = |e: &super::HeaderName| e.lower.capacity() + e.original.capacity();
        let keys: usize = f.positions.keys().map(String::capacity).sum();
        let held = f.entries.iter().map(bytes).sum::<usize>() + keys;
        assert_eq!(f.name_bytes, held);
    }

    #[test]
    fn lean_names_answer_as_indexed_names() {
        for count in [1, 15, 16, 17, 40] {
            let (mut lean, mut full) = (HeaderFields::default(), HeaderFields::default());
            let mut names: Vec<String> = (0..count).map(|i| format!("X-Name-{i}")).collect();
            for (i, name) in names.iter().enumerate() {
                lean.push_lean(name, i as u32);
                full.push(name.to_ascii_lowercase(), name.clone(), i as u32);
            }
            check(&lean, &names);
            check(&full, &names);
            names[0] = "x-NAME-0".to_string();
            lean.set_original(0, &names[0]);
            full.set_original(0, &names[0]);
            check(&lean, &names);
            check(&full, &names);
            while !names.is_empty() {
                let i = names.len() / 2;
                names.remove(i);
                lean.remove(i as u32);
                full.remove(i as u32);
                check(&lean, &names);
                check(&full, &names);
            }
        }
    }
}
