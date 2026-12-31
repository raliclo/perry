//! The idle reclaim opens on a minor. Started seconds after an ordinary minor,
//! while the program allocated nothing, that minor finds the survivors of the
//! previous one and nothing else: 100 % alive. The reading must not stand for
//! what the program allocates. Taken as such it promoted the next nurseries
//! unread, garbage included, and the nursery cap then grew on those bytes.

use super::super::idle_reclaim::test_support::*;
use super::super::promote_in_place::{
    InPlacePromotionTestGuard, minor_saw_survivors_only, seed_young_survival_for_tests,
};
use super::super::tenuring::scavenge_nursery_cap_effective_bytes;
use super::super::*;
use super::support::*;

/// Live strings: together above what the bounded probe marks before it takes a
/// nursery for live (2/75 of 4 MB), and below 4 % of the nursery each minor.
const LIVE: u32 = 14;
const LIVE_BYTES: usize = 10_000;

fn string(bytes: usize, fill: u8) -> usize {
    let text = vec![fill; bytes];
    crate::string::js_string_from_bytes(text.as_ptr(), bytes as u32) as usize
}

fn eden_allocated_bytes() -> usize {
    crate::arena::copying_from_space_in_use_bytes()
        .saturating_sub(crate::arena::copying_active_survivor_in_use_bytes())
}

/// The program allocates one nursery of strings and keeps none of them.
fn fill_the_nursery_with_garbage() {
    let cap = scavenge_nursery_cap_effective_bytes();
    while eden_allocated_bytes() < cap {
        string(1000, b'g');
    }
}

fn assert_live_strings() {
    for slot in 0..LIVE {
        let addr = (js_shadow_slot_get(slot) & POINTER_MASK) as *const crate::string::StringHeader;
        let bytes = unsafe {
            std::slice::from_raw_parts(crate::string::string_data(addr), (*addr).byte_len as usize)
        };
        assert_eq!(bytes.len(), LIVE_BYTES, "slot {slot}");
        assert!(
            bytes.iter().all(|b| *b == b'a' + slot as u8),
            "the string in slot {slot} must be intact"
        );
    }
}

/// Runs the program's shape: a full nursery of garbage, a minor, an idle
/// reclaim right after it, then two more nurseries of garbage.
#[test]
fn an_idle_minor_right_after_a_minor_leaves_the_nursery_policy_alone() {
    let _guard = CopyingNurseryTestGuard::new(LIVE);
    let _triggers = GcTriggerThresholdTestGuard::suppress_automatic_triggers();
    let _promote = InPlacePromotionTestGuard::untraced();
    let _reducer = IdleReclaimTestGuard::new(0);
    seed_young_survival_for_tests(0);
    for slot in 0..LIVE {
        js_shadow_slot_set(slot, string_bits(string(LIVE_BYTES, b'a' + slot as u8)));
    }
    let cap = scavenge_nursery_cap_effective_bytes();

    fill_the_nursery_with_garbage();
    let first = collect_minor_trace(GcTriggerKind::ArenaBytes);
    assert!(first.copying_nursery.eligible);
    let measured = last_young_survival_permille().expect("a traced minor measures");
    assert!(
        measured < 100,
        "the program drops nearly all it allocates: {measured}"
    );

    // The park observes the minor; three quiet seconds later it is owed.
    let minors = gc_collection_count();
    assert!(matches!(idle_reclaim_park_hook(1000), ParkVerdict::Park(_)));
    for _ in 0..10_000 {
        set_test_now_ms(Some(IDLE_RECLAIM_QUIET_MS));
        let _ = idle_reclaim_park_hook(1000);
        if !gc_budgeted_cycle_active() {
            break;
        }
    }
    assert_eq!(thread_attempts(), 1, "LIVE SUBJECT: the idle reclaim ran");
    assert!(gc_collection_count() > minors);
    assert_live_strings();
    let after_idle = last_young_survival_permille().expect("still measured");
    assert!(
        after_idle < 100,
        "the idle minor saw only survivors; its reading ({after_idle}) must not replace \
         the one of a full nursery ({measured})"
    );

    // What the program allocates still dies: nothing of it may reach old-gen,
    // and the nursery keeps its size.
    let old = crate::arena::old_gen_in_use_bytes();
    let unread = untraced_promotion_cycles();
    for round in 0..3 {
        fill_the_nursery_with_garbage();
        let minor = collect_minor_trace(GcTriggerKind::ArenaBytes);
        assert!(minor.copying_nursery.eligible, "round {round}");
        assert!(
            !minor.copying_nursery.in_place_promotion,
            "round {round}: a nursery of garbage must not be promoted whole"
        );
        assert_live_strings();
    }
    assert_eq!(untraced_promotion_cycles(), unread);
    let grown = crate::arena::old_gen_in_use_bytes().saturating_sub(old);
    assert!(
        grown <= 2 * LIVE as usize * LIVE_BYTES,
        "only the live strings may age into old-gen, not {grown} bytes"
    );
    assert_eq!(scavenge_nursery_cap_effective_bytes(), cap);
}

/// The nursery is not resized on what an unread promotion assumed.
#[test]
fn an_untraced_promotion_does_not_resize_the_nursery() {
    let _guard = CopyingNurseryTestGuard::new(LIVE);
    let _triggers = GcTriggerThresholdTestGuard::suppress_automatic_triggers();
    let _promote = InPlacePromotionTestGuard::untraced();
    for slot in 0..LIVE {
        js_shadow_slot_set(slot, string_bits(string(LIVE_BYTES, b'a' + slot as u8)));
    }
    let cap = scavenge_nursery_cap_effective_bytes();
    let unread = untraced_promotion_cycles();
    for _ in 0..3 {
        seed_young_survival_for_tests(1000);
        for slot in 0..LIVE {
            js_shadow_slot_set(slot, string_bits(string(LIVE_BYTES, b'a' + slot as u8)));
        }
        fill_the_nursery_with_garbage();
        collect_minor_trace(GcTriggerKind::ArenaBytes);
        assert_live_strings();
    }
    assert!(
        untraced_promotion_cycles() >= unread + 3,
        "LIVE SUBJECT: the promotions must have been untraced; declined because: {}",
        crate::gc::copying::last_untraced_decline_reason()
    );
    assert_eq!(scavenge_nursery_cap_effective_bytes(), cap);
}

#[test]
fn only_a_high_reading_of_a_short_window_is_left_out() {
    const MB: usize = 1 << 20;
    // Nothing allocated since the last minor, all of its survivors alive.
    assert!(minor_saw_survivors_only(0, 4 * MB, MB / 2, MB / 2));
    assert!(minor_saw_survivors_only(MB - 1, 4 * MB, 2 * MB, 2 * MB));
    // A quarter of the window or more describes the program.
    assert!(!minor_saw_survivors_only(MB, 4 * MB, 2 * MB, 2 * MB));
    assert!(!minor_saw_survivors_only(4 * MB, 4 * MB, 4 * MB, 4 * MB));
    // Garbage is evidence in any window.
    assert!(!minor_saw_survivors_only(0, 4 * MB, 1000, 899));
    assert!(minor_saw_survivors_only(0, 4 * MB, 1000, 900));
}
