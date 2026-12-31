//! R-KNOWN-READ: a named read that gives one known value at every receiver.
use super::*;

/// What every evaluation of the read gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KnownRead {
    Undefined,
    /// An integer Number, never `-0`.
    Number(i64),
}

/// `DOE_KNOWN_READS`: a comma list of `absent`, `inherited`, `blind` (drops
/// the proofs, so that the wrong-answer programs must fail) and `log`.
fn arm(name: &str) -> bool {
    static ON: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ON.get_or_init(|| std::env::var("DOE_KNOWN_READS").unwrap_or_default())
        .split(',')
        .any(|a| a == name)
}

/// The one value a read of `a` (`key`) gives on every receiver token of
/// `toks`, or `None`. `undefined` and `null` beside the objects throw before
/// the lookup (ECMA-262 7.1.18): the caller tests for them. No other
/// primitive, no unknown value and no left-out source may flow.
///
/// Each receiver is an instance of a layout no unknown code holds
/// (`prefix_stable`) that never owns the key, and OrdinaryGet (10.1.8.1)
/// - reaches the end of the chain without it (`instance_absent`): `undefined`;
/// - or stops at program prototypes that have the key before any code can read
///   through them (`present_from_start`: a settled store or the private window
///   of a constructor function, no delete, no redefinition, no escape), as
///   data. The holder's node has every value the program ever stores there:
///   one integer Number, and nothing else, is the value.
pub(in crate::derive) fn known_read(
    m: &Model,
    by_id: &FxHashMap<TmplId, &TemplateFacts>,
    key: &str,
    a: Atom,
    toks: &[Tok],
    prim: u16,
    dropped: bool,
) -> Option<KnownRead> {
    let (absent, inherited) = (arm("absent"), arm("inherited"));
    if !absent && !inherited
        || m.unseen_module_runs
        || m.aborted
        || m.optimistic_json_key
        || m.is_private_atom(a)
        || dropped
        || toks.is_empty()
        || prim & !(prim::NULL | prim::UNDEF) != 0
    {
        return None;
    }
    let mut one = None;
    for &t in toks {
        let TokKind::Obj(tm, _) = m.toks[t as usize] else {
            return None;
        };
        let tf = by_id.get(&tm).filter(|tf| tf.prefix_stable)?;
        if !arm("blind") && (!key_unwritten(m, tf, key, a) || may_own_data_key(m, tm, a)) {
            return None;
        }
        let v = if absent && instance_absent(m, tf, t, key, a) {
            KnownRead::Undefined
        } else if inherited {
            KnownRead::Number(inherited_number(m, tf, t, key, a)?)
        } else {
            return None;
        };
        if *one.get_or_insert(v) != v {
            return None;
        }
    }
    one
}

/// The one integer every holder of `a` on `t`'s chain keeps.
fn inherited_number(m: &Model, tf: &TemplateFacts, t: Tok, key: &str, a: Atom) -> Option<i64> {
    let mut one = None;
    for (h, n) in lookup_holders(m, tf, t, key, a).ok()? {
        let TokKind::Proto(tm) = m.toks[h as usize] else {
            return None;
        };
        let accessor = m
            .accessor_keys
            .get(&h)
            .is_some_and(|ks| m.accessor_key_in(ks, a));
        let settled = m.settled_proto.contains_key(&(tm, a)) || m.filled_keys.contains(&(tm, a));
        let held = !accessor && settled && present_from_start(m, h, a);
        if !(held || arm("blind")) || m.nodes[n as usize].dropped() {
            return None;
        }
        let (lo, hi) = crate::bindings::number_range(m, n)?;
        if lo != hi || lo.unsigned_abs() > 1 << 53 || *one.get_or_insert(lo) != lo {
            return None;
        }
    }
    one
}

/// The known reads of `module`, by (source offset, key): the value and
/// whether the receiver may be `undefined` or `null`. Every record at the
/// site must agree.
pub fn known_reads_of(
    pf: &crate::ProgramFacts,
    module: usize,
) -> std::collections::BTreeMap<(u32, String), (KnownRead, bool)> {
    let mut out = std::collections::BTreeMap::new();
    let mut refused = std::collections::BTreeSet::new();
    let nullish = prim::NULL | prim::UNDEF;
    for s in pf.sites.iter().filter(|s| s.module as usize == module) {
        let site = (s.byte_offset, s.key.clone());
        let Some(v) = s.known_read.filter(|_| s.byte_offset != 0) else {
            refused.insert(site);
            continue;
        };
        let nullable = s.receiver_prims & nullish != 0;
        let e = out.entry(site.clone()).or_insert((v, nullable));
        if e.0 != v {
            refused.insert(site);
        }
        e.1 |= nullable;
    }
    out.retain(|site, _| !refused.contains(site));
    if arm("log") {
        for ((at, key), (v, nullable)) in &out {
            eprintln!("KNOWN_READ {module}@{at} .{key} {v:?} nullable={nullable}");
        }
    }
    out
}
