//! Reads of the global object: declared globals, their getters and shaped keys.

use super::*;

/// Global `n`, whose value the realm declares (`birth`: namespace `Error`,
/// `Math`; the object Node's `get navigator` returns), read off the
/// global object `t` (`globalThis.Error`, or the bare name off
/// the HIR sentinel, the same object): what the program stored under the
/// key (the global's field, as for a program-owned global), and the
/// realm's value. A key some other writer may have written
/// (`global_value_written`: unmodeled code, an accessor, a write under any
/// key) also reads ⊤, and what the program stored there reaches unmodeled
/// code; a later such write replays the read (`NativeMiss::Global`) to the
/// same result.
pub(super) fn declared_global_load(m: &mut Model, t: Tok, birth: Tok, n: &str, dst: NodeId) {
    declared_global_value(m, t, n, dst);
    m.add_tok(dst, birth);
}

/// Global `n`, an accessor of the global object whose getter the runtime
/// declares (`localStorage.<get>`: `returns(fresh(Storage.prototype))`):
/// a read of the bare name or of `globalThis.n` calls that getter on the
/// global object, the one getter call per key (`effects::getter_load`), so
/// every read sees the one object it births; plus what the program stored
/// under the key, as for `declared_global_load`.
pub(super) fn declared_global_getter(
    m: &Model,
    n: &str,
) -> Option<&'static perry_hir::realm_manifest::RealmEntry> {
    if m.unit_mode {
        return None;
    }
    super::effects::declared_at(n, "<get>").filter(|e| !e.effects.is_empty())
}

pub(super) fn declared_global_getter_load(
    m: &mut Model,
    t: Tok,
    e: &'static perry_hir::realm_manifest::RealmEntry,
    n: &str,
    dst: NodeId,
) {
    declared_global_value(m, t, n, dst);
    let g = m.tok(TokKind::Builtin(BuiltinNs::GlobalThis));
    let a = m.atom(n);
    super::effects::getter_load(m, e, g, a, dst);
}

/// GLOBS1: a computed read `globalThis[k]` whose key has a known shape
/// (`"on" + type`). The global object is an ordinary object (ECMA-262 9.3,
/// 19): [[Get]] (10.1.8.1) reads its own property under ToPropertyKey(k)
/// (7.1.19) or, absent, `Object.prototype`'s. Its own keys are the realm's
/// declared layout (perry-runtime global_this/populate.rs, the `%Global%`
/// declaration) and what the program stores. So the read is the union of
/// the named read of every declared global the shape can spell (the same
/// arm as `globalThis.n`: a getter runs as it does there), of every
/// program global it can spell, now or named later (`global_field` replays
/// the read), of the stores under unknown String keys (`global_any_read`),
/// of `Object.prototype` under the key, and `undefined`. A key a write by
/// unmodeled code may have made (any key: `STAR_KEY`) reads ⊤, now or on
/// that write's replay (`NativeMiss::Global`).
///
/// GALL: under a key of no shape (`Key::any()`: an unknown String, an
/// index, an element read) the read is the same set for every site: the
/// union of every own value of the global object and of `Object.prototype`
/// under any key. That union is one node of the global object (its
/// any-key read, as an ordinary object's is its `all_fields` node), filled
/// once by the rule below and kept complete by the same replays (a global
/// named later: `global_shaped_replay`; a write by unmodeled code:
/// `NativeMiss::Global`); each such read is an edge from it. Per site, the
/// union took one named read of every declared and program global per
/// receiver token: work (sites x globals) and a successor of every
/// global's field and G2 store field per site (next.js: 97k work per
/// element read of a ⊤ receiver, 76% of the widened solve).
pub(super) fn global_shaped_read(m: &mut Model, t: Tok, key: Key, dst: NodeId) {
    if matches!(key, Key::Any(0)) {
        let all = match m.global_all {
            Some(n) => n,
            None => {
                let n = m.node_l("global-all");
                m.global_all = Some(n);
                global_key_read(m, t, key, n);
                n
            }
        };
        m.edge(all, dst);
        return;
    }
    global_key_read(m, t, key, dst);
}

/// `global_shaped_read`'s rule for one destination.
fn global_key_read(m: &mut Model, t: Tok, key: Key, dst: NodeId) {
    let mut names: Vec<String> = Vec::new();
    if let Some(s) = m.declarations.named("%Global%", m) {
        for p in &m.declarations.shape(s).properties {
            let n = match p.key.strip_prefix("@@") {
                Some(wk) => format!("{WK_PREFIX}{wk}"),
                None => p.key.to_string(),
            };
            if m.key_may_name_str(key, &n) {
                names.push(n);
            }
        }
    }
    let mut done: Vec<Atom> = Vec::new();
    for n in names {
        let a = m.atom(&n);
        done.push(a);
        tok_load(m, t, Key::Named(a), dst);
    }
    let star = m.atom(crate::STAR_KEY);
    let fields: Vec<Atom> = m.global_fields.iter().map(|(a, _)| *a).collect();
    for a in fields {
        if a != star && !done.contains(&a) && m.key_may_name(key, a) {
            tok_load(m, t, Key::Named(a), dst);
        }
    }
    m.global_shaped_reads.push((t, key, dst));
    super::native_protocol::global_any_read_key(m, key, dst);
    if super::native_protocol::global_value_stored(m, t, star) {
        m.add_top(dst, |_| {
            "globalThis[shaped key] written by unmodeled code".into()
        });
        m.add_prim(dst, prim::ALL);
    } else {
        super::native_protocol::global_maybe_deleted(m, t, star, dst);
        let f = m.node_l("global-shaped-read");
        m.native_missing.push((t, star, NativeMiss::Global(dst, f)));
    }
    let op = m.tok(TokKind::ObjectProto);
    tok_load(m, op, key, dst);
    m.add_prim(dst, prim::UNDEF);
}

fn declared_global_value(m: &mut Model, t: Tok, n: &str, dst: NodeId) {
    if super::native_protocol::global_any_names(m, n) {
        super::native_protocol::global_any_read(m, n, dst);
    }
    if n == "navigator" {
        super::native_protocol::global_def_nav_read(m, dst);
    }
    if !m.unit_mode {
        let a = m.atom(n);
        let g = m.tok(TokKind::Builtin(BuiltinNs::GlobalThis));
        let f = global_field(m, g, a);
        m.edge(f, dst);
        if super::native_protocol::global_value_stored(m, t, a) {
            m.add_top(dst, |_| format!("globalThis.{n} written by unmodeled code"));
            m.add_prim(dst, prim::ALL);
            let r = m.reason(&format!("globalThis.{n} reaches unmodeled code"));
            m.sink_node(f, r);
        } else {
            super::native_protocol::global_maybe_deleted(m, t, a, dst);
            m.native_missing.push((t, a, NativeMiss::Global(dst, f)));
        }
    }
}

/// The value the realm declares for global `n` other than a namespace
/// (`ns_by_name`) or a function (`global_function`): `navigator`, a
/// getter-only accessor (Node 26: `get navigator`, no setter,
/// configurable), whose getter returns the realm's one navigator object.
/// Whole-program only: a unit does not see the other units' writes.
pub(super) fn realm_global_object(m: &Model, n: &str) -> bool {
    n == "navigator" && !m.unit_mode
}

/// REALMVAL: `n` is an own member of the global object's realm declaration
/// (`%Global%`, the generated table: fetch_globals.rs `realm_decl!`); any
/// other name is a program key or inherited from `Object.prototype`.
pub(super) fn global_own_declared(n: &str) -> bool {
    members::realm_entry("%Global%").is_some_and(|e| e.own.iter().any(|p| !p.symbol && p.key == n))
}
