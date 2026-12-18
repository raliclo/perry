//! The page table holds its objects weakly: the collector rewrites a moved one and
//! marks a dead one, and the host hears of a dead id once, before it is reused.

use super::*;
use crate::gc::RuntimeHandle;
use crate::value;

fn released() -> Vec<u32> {
    super::tests::page::RELEASED.with(|released| released.borrow().clone())
}

/// A page object the program keeps no reference to, by id.
#[inline(never)]
fn dropped_page() -> u32 {
    perry_web_ffi_page_id(perry_web_ffi_page_new())
}

fn moving_collections() -> (
    gc::CopyingNurseryTestGuard,
    gc::knob_overrides::ForcedEvacuationTestGuard,
    crate::arena::ProtectionModeGuard,
) {
    let guards = (
        gc::CopyingNurseryTestGuard::new(0),
        gc::knob_overrides::ForcedEvacuationTestGuard::on(),
        crate::arena::ProtectionModeGuard::set(crate::arena::FromSpaceProtection::PoisonOnly),
    );
    gc::register_runtime_handle_root_scanner_for_tests();
    // The nursery guard empties the scanner registry; without this one a moving
    // collection leaves `PAGE_OBJECT`'s family prototype at its old address.
    gc::gc_register_mutable_root_scanner(crate::object::scan_object_cache_roots_mut);
    let _ = crate::object::js_get_global_this();
    guards
}

#[test]
fn a_page_object_keeps_its_identity_across_a_moving_minor_and_a_full_collection() {
    let _moving = moving_collections();
    let _triggers = gc::GcTriggerThresholdTestGuard::suppress_automatic_triggers();
    let scope = RuntimeHandleScope::new();
    let kept = scope.root_nanbox_f64(f64::from_bits(perry_web_ffi_page_new()));
    let id = perry_web_ffi_page_id(kept.get_nanbox_u64());
    let born = kept.get_nanbox_u64();

    gc::gc_collect_minor();
    assert_ne!(
        kept.get_nanbox_u64(),
        born,
        "the minor must move the object"
    );
    assert_eq!(perry_web_ffi_page_object(id), kept.get_nanbox_u64());

    gc::js_gc_collect();
    assert_eq!(perry_web_ffi_page_object(id), kept.get_nanbox_u64());
    assert_eq!(perry_web_ffi_page_id(kept.get_nanbox_u64()), id);
    let text = value::js_jsvalue_to_string(f64::from_bits(perry_web_ffi_page_object(id)));
    assert_eq!(
        crate::string::string_as_str(text),
        format!("the page object number {id}")
    );
    assert!(released().is_empty());
}

#[test]
fn a_dropped_page_object_is_released_once_and_its_id_only_then_reused() {
    let _moving = moving_collections();
    let _triggers = gc::GcTriggerThresholdTestGuard::suppress_automatic_triggers();
    let scope = RuntimeHandleScope::new();
    let kept = scope.root_nanbox_f64(f64::from_bits(perry_web_ffi_page_new()));
    let held = scope.root_nanbox_f64(f64::from_bits(perry_web_ffi_page_new()));
    let id = perry_web_ffi_page_id(held.get_nanbox_u64());

    // Reachable: no collection releases it, and the table does not keep it alive.
    gc::gc_collect_minor();
    gc::js_gc_collect();
    let _also_kept = scope.root_nanbox_f64(f64::from_bits(perry_web_ffi_page_new()));
    assert!(released().is_empty());
    assert_eq!(perry_web_ffi_page_object(id), held.get_nanbox_u64());

    held.set_nanbox_u64(value::TAG_UNDEFINED);
    gc::js_gc_collect();
    // Dead, but the host is told only by the next birth, outside the collection,
    // and until then the id answers no object and is not given out.
    assert!(released().is_empty());
    assert_eq!(perry_web_ffi_page_object(id), value::TAG_UNDEFINED);
    let next = PAGES.with(|pages| pages.borrow().live.next_id(u32::MAX));
    assert_ne!(next, Some(id));

    let reborn = scope.root_nanbox_f64(f64::from_bits(perry_web_ffi_page_new()));
    assert_eq!(released(), [id]);
    assert_eq!(perry_web_ffi_page_id(reborn.get_nanbox_u64()), id);
    assert_eq!(perry_web_ffi_page_object(id), reborn.get_nanbox_u64());

    gc::gc_collect_minor();
    gc::js_gc_collect();
    perry_web_ffi_page_new();
    assert_eq!(released(), [id]);
    assert_eq!(perry_web_ffi_page_id(kept.get_nanbox_u64()), 1);
}

#[test]
fn a_page_object_that_dies_young_is_released_after_a_minor() {
    let _moving = moving_collections();
    let _triggers = gc::GcTriggerThresholdTestGuard::suppress_automatic_triggers();
    let id = dropped_page();
    gc::gc_collect_minor();
    assert_eq!(perry_web_ffi_page_object(id), value::TAG_UNDEFINED);
    perry_web_ffi_page_new();
    assert_eq!(released(), [id]);
}

#[test]
fn page_objects_register_no_weak_holder() {
    gc::register_runtime_handle_root_scanner_for_tests();
    for _ in 0..8 {
        perry_web_ffi_page_new();
    }
    assert!(!crate::weakref::weak_target_holders_allocated());
}

/// xorshift64*: the stress below must replay the same steps for a seed.
fn next(state: &mut u64) -> u64 {
    *state ^= *state >> 12;
    *state ^= *state << 25;
    *state ^= *state >> 27;
    state.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

/// Releases so far, by id.
fn releases() -> std::collections::HashMap<u32, usize> {
    let mut releases = std::collections::HashMap::new();
    for id in released() {
        *releases.entry(id).or_default() += 1;
    }
    releases
}

/// Page births, drops and collections in a seeded order, with collections the
/// schedule knobs add on top (`PERRY_GC_SCHEDULE_SEED`). After every step each kept
/// object is what its id names, and an id is released at most once per birth and
/// born again only after its release.
#[test]
fn page_identity_and_release_hold_under_a_seeded_mix_of_collections() {
    let _moving = moving_collections();
    let scope = RuntimeHandleScope::new();
    let slots: Vec<RuntimeHandle<'_>> = (0..16)
        .map(|_| scope.root_nanbox_u64(value::TAG_UNDEFINED))
        .collect();
    let mut births = std::collections::HashMap::<u32, usize>::new();
    for seed in [0x9E37_79B9_7F4A_7C15_u64, 7, 0xDEAD_BEEF] {
        let mut state = seed;
        for _ in 0..400 {
            let roll = next(&mut state);
            let slot = &slots[(roll >> 8) as usize % slots.len()];
            match roll % 8 {
                0..=3 => {
                    let object = perry_web_ffi_page_new();
                    *births.entry(perry_web_ffi_page_id(object)).or_default() += 1;
                    slot.set_nanbox_u64(object);
                }
                4 | 5 => slot.set_nanbox_u64(value::TAG_UNDEFINED),
                6 => {
                    gc::gc_collect_minor();
                }
                _ => gc::js_gc_collect(),
            }
            for slot in &slots {
                let bits = slot.get_nanbox_u64();
                if bits != value::TAG_UNDEFINED {
                    let id = perry_web_ffi_page_id(bits);
                    assert_eq!(perry_web_ffi_page_object(id), bits);
                }
            }
            let releases = releases();
            for (id, &born) in &births {
                let freed = releases.get(id).copied().unwrap_or(0);
                assert!(
                    freed <= born && born <= freed + 1,
                    "id {id}: {born} births, {freed} releases"
                );
            }
        }
        // Once nothing is kept, every birth but the newest has been released.
        for slot in &slots {
            slot.set_nanbox_u64(value::TAG_UNDEFINED);
        }
        gc::js_gc_collect();
        let newest = perry_web_ffi_page_id(perry_web_ffi_page_new());
        *births.entry(newest).or_default() += 1;
        let releases = releases();
        for (id, &born) in &births {
            let expected = born - usize::from(*id == newest);
            assert_eq!(releases.get(id).copied().unwrap_or(0), expected, "id {id}");
        }
    }
}
