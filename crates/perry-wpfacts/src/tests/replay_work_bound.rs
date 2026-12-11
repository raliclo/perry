//! A replay that attaches a new rule to its own node replays that rule in
//! turn, inside the same `Model::cons` call: the solve's fixpoint loop never
//! regains control. The work bound still stops such a cycle, because every
//! queued replay is charged and checks the bound (`Model::replay_one`).
use crate::model::{prim, Cons, Model, NodeId};
use std::cell::Cell;

thread_local! {
    static REPLAYS: Cell<u64> = const { Cell::new(0) };
}

/// Far above what the bound lets through: reaching it means the replays
/// are no longer bounded, and the test fails instead of hanging.
const RUNAWAY: u64 = 1_000_000;

/// Each replay of an `IntegerEqual` attaches the next value's rule to the
/// same node, a rule the node does not have yet.
fn attach_next(m: &mut Model, n: NodeId, c: Cons) {
    let replays = REPLAYS.with(|r| {
        r.set(r.get() + 1);
        r.get()
    });
    assert!(
        replays < RUNAWAY,
        "self-replaying rules ran past the work bound"
    );
    if let Cons::IntegerEqual { value, dst } = c {
        m.cons(
            n,
            Cons::IntegerEqual {
                value: value + 1,
                dst,
            },
        );
    }
}

#[test]
fn the_work_bound_stops_a_rule_that_keeps_replaying_itself() {
    REPLAYS.with(|r| r.set(0));
    let mut m = Model::default();
    m.max_work = 10_000;
    let n = m.node_l("cycle");
    let dst = m.node_l("cycle-result");
    m.add_prim(n, prim::NUM);
    m.replay_hook = Some(attach_next);
    m.cons(n, Cons::IntegerEqual { value: 0, dst });
    let replays = REPLAYS.with(Cell::get);
    assert!(m.aborted, "the solve stops at the work bound");
    assert!(m.replay_q.is_empty() && !m.replaying);
    assert!(
        replays > 1 && replays <= m.max_work,
        "{replays} replays for a work bound of {}",
        m.max_work
    );
}
