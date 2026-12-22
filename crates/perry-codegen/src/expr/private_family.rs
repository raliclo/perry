//! #11791: the private elements of a class born on its static family layout
//! (`layout_families`): the private fields (`FamilyKey::Private`) and the
//! class brand (`FamilyKey::Brand`).
//!
//! The layout lists each element at a fixed slot that holds the hole until
//! the element is defined, so on a receiver whose layout word is one of the
//! family's the element is present exactly while its slot is not the hole.
//! A hit is one compare with the class's word and one load, with no site
//! state. A receiver on any other word (a class
//! evaluation's copy, an object with an overflow, a replacement object a
//! parent constructor returned) takes the runtime path, the only source of a
//! verdict or a throw.

use perry_hir::Expr;

use crate::layout_families::FamilyKey;
use crate::types::{DOUBLE, I1, I32, I64, I8};

use super::FnCtx;

/// The family words a site compares at most: the declaring class's layouts
/// and its first descendants'.
const MAX_WORDS: usize = 4;

/// A family layout word: a constant of the image's ordinal plan, or the
/// descriptor whose `layout_id` holds it where the plan names none.
#[derive(Clone, Debug)]
enum Word {
    Constant(u32),
    Descriptor(String),
}

/// One private element of a class family: its slot and the layout words that
/// hold it there.
#[derive(Clone, Debug)]
pub(crate) struct FamilyElement {
    pub(super) slot: u32,
    words: Vec<Word>,
    /// The program facts prove the receiver an instance of family classes
    /// that all hold the element at `slot` ([`FamilyElement::on_receiver`]):
    /// no test of the receiver or its word.
    pub(super) proven: bool,
}

/// The private element stored under `spelling` of the class whose runtime id
/// is `class_id`, when its instances are born on a static family layout. A
/// descendant that is no family, or whose words
/// are past [`MAX_WORDS`], is not among them: its instances take the miss.
pub(crate) fn element(ctx: &FnCtx<'_>, class_id: u32, spelling: &str) -> Option<FamilyElement> {
    if (crate::target_layout::target_is_ilp32(ctx.target_triple)
        && !crate::target_layout::wasm32_lowering(ctx.target_triple))
        || !crate::layout_desc::layouts_enabled(true, ctx.target_triple)
    {
        return None;
    }
    let families = &ctx.program_layouts.families;
    let at = |keys: &[(FamilyKey, u32)]| {
        keys.iter()
            .find(|(k, _)| k.is_private() && k.spelling() == spelling)
            .map(|(_, slot)| *slot)
    };
    let own = families.get(&class_id)?;
    let slot = at(&own.keys)?;
    let descends = |mut id: u32| {
        for _ in 0..64 {
            match families.get(&id) {
                Some(f) if f.parent_class_id == class_id => return true,
                Some(f) if f.parent_class_id != 0 => id = f.parent_class_id,
                _ => return false,
            }
        }
        false
    };
    let plan = crate::layout_ordinals::current_plan();
    let mut words = Vec::new();
    for f in std::iter::once(own).chain(families.values().filter(|f| descends(f.class_id))) {
        let layouts = std::iter::once((None, &f.keys)).chain(
            f.variants
                .iter()
                .enumerate()
                .map(|(i, v)| (Some(i), &v.keys)),
        );
        for (variant, keys) in layouts {
            if words.len() == MAX_WORDS {
                return Some(FamilyElement {
                    slot,
                    words,
                    proven: false,
                });
            }
            if at(keys) != Some(slot) {
                continue;
            }
            let desc = crate::layout_desc::note_family_variant_desc_use(f.class_id, variant);
            words.push(
                match plan.descriptor_template_word(desc.trim_start_matches('@')) {
                    Some(word) => Word::Constant(word),
                    None => Word::Descriptor(desc),
                },
            );
        }
    }
    Some(FamilyElement {
        slot,
        words,
        proven: false,
    })
}

impl FamilyElement {
    /// This element at a site whose receiver expression is `receiver`: proven
    /// when every class the facts give the receiver is a family that keeps
    /// the element at this slot. Such an object keeps every layout key at its
    /// slot for life, so only the hole test is left, as for a public field
    /// (`wpfacts_access::prove`). The facts do not say that the element is
    /// present, and check mode, which witnesses each fact at its use, keeps
    /// the word test.
    pub(crate) fn on_receiver(mut self, ctx: &FnCtx<'_>, receiver: &Expr, spelling: &str) -> Self {
        self.proven = !crate::verify_facts::enabled()
            && super::wpfacts_access::proven_receiver_classes(ctx, receiver).is_some_and(
                |(classes, nullable)| {
                    !nullable
                        && classes.iter().all(|&cid| {
                            super::wpfacts_access::family_private_slot(ctx, cid, spelling)
                                == Some(self.slot)
                        })
                },
            );
        self
    }
}

/// `i1`: the receiver's layout word `word` (an `i32`) is one of `el`'s.
pub(super) fn emit_word_test(ctx: &mut FnCtx<'_>, el: &FamilyElement, word: &str) -> String {
    let blk = ctx.block();
    let mut hit = String::new();
    for expected in &el.words {
        let same = match expected {
            Word::Constant(expected) => blk.icmp_eq(I32, word, &(*expected as i32).to_string()),
            Word::Descriptor(desc) => {
                let offset = crate::layout_desc::DESC_LAYOUT_ID_OFFSET.to_string();
                let at = blk.gep(I8, desc, &[(I64, &offset)]);
                let expected = blk.load(I32, &at);
                let same = blk.icmp_eq(I32, word, &expected);
                // An unregistered descriptor holds 0 or the startup marker,
                // neither an ordinary layout word.
                let tag = (crate::runtime_abi::LAYOUT_TAG as i32).to_string();
                let row = blk.sub(I32, &expected, &tag);
                let span = crate::runtime_abi::LAYOUT_ORDINARY_END - crate::runtime_abi::LAYOUT_TAG;
                let registered = blk.icmp_ult(I32, &row, &span.to_string());
                blk.and(I1, &same, &registered)
            }
        };
        hit = if hit.is_empty() {
            same
        } else {
            blk.or(I1, &hit, &same)
        };
    }
    hit
}

/// The address of `el`'s slot on the object whose biased receiver bits are
/// `biased` (`receiver_range`).
pub(super) fn emit_slot_ptr(ctx: &mut FnCtx<'_>, el: &FamilyElement, biased: &str) -> String {
    let base =
        crate::target_layout::object_slot_base_bytes(ctx.target_triple, ctx.program_layouts.form());
    super::receiver_range::emit_field_ptr(
        ctx.block(),
        biased,
        (base + 8 * u64::from(el.slot)) as i64,
    )
}

/// `i1`: `el` is present on the receiver, whose word is one of `el`'s.
pub(super) fn emit_present(ctx: &mut FnCtx<'_>, el: &FamilyElement, biased: &str) -> String {
    let slot = emit_slot_ptr(ctx, el, biased);
    let blk = ctx.block();
    let held = blk.load(I64, &slot);
    blk.icmp_ne(I64, &held, crate::nanbox::TAG_HOLE_I64)
}

/// Branch to `hit_l` when the boxed value `obj` is a receiver on one of
/// `el`'s words that holds the element, else to `miss_l`.
///
/// No site of a family tests for a fresh evaluation of the class: a template
/// evaluated per expression is no family with private elements
/// (`layout_families::own_keys`), so a receiver on the family's word is the
/// one evaluation's.
pub(crate) fn emit_branch(
    ctx: &mut FnCtx<'_>,
    el: &FamilyElement,
    obj: &str,
    hit_l: &str,
    miss_l: &str,
) {
    let bits = ctx.block().bitcast_double_to_i64(obj);
    let recv = super::receiver_range::emit_fused_receiver_test(ctx.block(), &bits);
    if el.proven {
        let present = emit_present(ctx, el, &recv.biased);
        ctx.block().cond_br(&present, hit_l, miss_l);
        return;
    }
    let word_idx = ctx.new_block("pfamily.word");
    let slot_idx = ctx.new_block("pfamily.slot");
    let word_l = ctx.block_label(word_idx);
    let slot_l = ctx.block_label(slot_idx);
    ctx.block()
        .cond_br(&recv.is_object_pointer, &word_l, miss_l);

    ctx.current_block = word_idx;
    let word_ptr = super::receiver_range::emit_field_ptr(ctx.block(), &recv.biased, 4);
    let word = ctx.block().load(I32, &word_ptr);
    let on_family = emit_word_test(ctx, el, &word);
    ctx.block().cond_br(&on_family, &slot_l, miss_l);

    ctx.current_block = slot_idx;
    let present = emit_present(ctx, el, &recv.biased);
    ctx.block().cond_br(&present, hit_l, miss_l);
}

/// Define private element `spelling` of class `class_id` on `this_val` with
/// `value` (the brand's is `true`): on a receiver at a family word whose slot
/// still holds the hole, one store; on every other, `claim`, the runtime's
/// definition, which throws when the element is already present.
pub(crate) fn emit_claim(
    ctx: &mut FnCtx<'_>,
    class_id: u32,
    spelling: &str,
    this_val: &str,
    value: &str,
    value_is_scalar: bool,
    claim: impl FnOnce(&mut FnCtx<'_>),
) {
    let Some(el) = element(ctx, class_id, spelling) else {
        claim(ctx);
        return;
    };
    let word_idx = ctx.new_block("pclaim.word");
    let slot_idx = ctx.new_block("pclaim.slot");
    let fill_idx = ctx.new_block("pclaim.fill");
    let miss_idx = ctx.new_cold_block("pclaim.runtime");
    let join_idx = ctx.new_block("pclaim.join");
    let word_l = ctx.block_label(word_idx);
    let slot_l = ctx.block_label(slot_idx);
    let fill_l = ctx.block_label(fill_idx);
    let miss_l = ctx.block_label(miss_idx);
    let join_l = ctx.block_label(join_idx);

    let bits = ctx.block().bitcast_double_to_i64(this_val);
    let recv = super::receiver_range::emit_fused_receiver_test(ctx.block(), &bits);
    ctx.block()
        .cond_br(&recv.is_object_pointer, &word_l, &miss_l);

    ctx.current_block = word_idx;
    let word_ptr = super::receiver_range::emit_field_ptr(ctx.block(), &recv.biased, 4);
    let word = ctx.block().load(I32, &word_ptr);
    let on_family = emit_word_test(ctx, &el, &word);
    ctx.block().cond_br(&on_family, &slot_l, &miss_l);

    ctx.current_block = slot_idx;
    let present = emit_present(ctx, &el, &recv.biased);
    ctx.block().cond_br(&present, &miss_l, &fill_l);

    ctx.current_block = fill_idx;
    let slot_ptr = emit_slot_ptr(ctx, &el, &recv.biased);
    let handle = super::receiver_range::emit_handle(ctx.block(), &recv.biased);
    let value_bits = ctx.block().bitcast_double_to_i64(value);
    super::put_value_store_ic::emit_static_store_ic_bookkeeping(
        ctx,
        &handle,
        &slot_ptr,
        value,
        &value_bits,
        "pclaim",
        value_is_scalar,
        Some(&miss_l),
        super::SlotStore::Init,
    );
    // GC_STORE_AUDIT(BARRIERED): the bookkeeping above classified the stored
    // bits; the slot held the hole, so there is no old value to log.
    ctx.block().store(DOUBLE, value, &slot_ptr);
    ctx.block().br(&join_l);

    ctx.current_block = miss_idx;
    claim(ctx);
    ctx.block().br(&join_l);
    ctx.current_block = join_idx;
}
