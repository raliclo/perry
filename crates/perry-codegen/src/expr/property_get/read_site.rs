//! EXPERIMENT (#10495): the inline check of a site that keeps where its last
//! answer was found. The rules are in perry-runtime
//! `object/layout_probe/read_site.rs`; the words are its `ReadSite`.

use crate::expr::FnCtx;
use crate::runtime_abi::{
    AGENT_PTR_READ_EPOCH, READ_CACHE, READ_CACHE_LEAF, READ_CACHE_OWN, READ_CACHE_WAYS,
    READ_EPOCH_NONE, READ_SITE_MISSES,
};
use crate::types::{DOUBLE, I8, I32, I64, PTR};

/// The probe's answer (`TAG_HOLE`: declined) for `args`, which are those of
/// `perry_probe_get`; `recv` is the biased receiver. Ends in a fresh block.
pub(super) fn emit_kept_read(
    ctx: &mut FnCtx<'_>,
    recv: &str,
    args: &[(&'static str, &str)],
) -> String {
    let id = ctx.next_site();
    let site = format!("@{}", ctx.site_global("perry_read_site_", id));
    // Three more ways of 28 bytes after the first four words.
    let words = if READ_CACHE & READ_CACHE_WAYS != 0 {
        15
    } else {
        4
    };
    ctx.typed_parse_rodata.push(format!(
        "{site} = private global [{words} x i64] zeroinitializer, align 8"
    ));
    if READ_CACHE & READ_CACHE_LEAF != 0 {
        let mut with_site = args.to_vec();
        with_site.push((PTR, site.as_str()));
        return ctx.block().call(DOUBLE, "perry_probe_get_keep", &with_site);
    }
    let [ask, word_same, load, keep, plain, done] = [
        "pget.site_ask",
        "pget.site_epoch",
        "pget.site_load",
        "pget.site_keep",
        "pget.site_plain",
        "pget.site_done",
    ]
    .map(|name| ctx.new_block(name));
    let label = |ctx: &FnCtx<'_>, block| ctx.block_label(block);
    let (ask_l, word_l, load_l) = (label(ctx, ask), label(ctx, word_same), label(ctx, load));
    let (keep_l, plain_l, done_l) = (label(ctx, keep), label(ctx, plain), label(ctx, done));

    // { u32 misses, u32 word, u64 epoch, u64 at, u64 receiver }
    let blk = ctx.block();
    let misses = blk.load(I32, &site);
    let asks = blk.icmp_ult(I32, &misses, &READ_SITE_MISSES.to_string());
    blk.cond_br(&asks, &ask_l, &plain_l);

    ctx.current_block = ask;
    let blk = ctx.block();
    let word_at = crate::expr::receiver_range::emit_field_ptr(blk, recv, 4);
    let word = blk.load(I32, &word_at);
    let kept_at = blk.gep(I8, &site, &[(I64, "4")]);
    let kept = blk.load(I32, &kept_at);
    let same = blk.icmp_eq(I32, &word, &kept);
    blk.cond_br(&same, &word_l, &keep_l);

    ctx.current_block = word_same;
    // `READ_EPOCH_NONE` is in no site.
    let absent = format!("inttoptr (i64 {READ_EPOCH_NONE} to ptr)");
    let now = crate::expr::agent_ptr::emit_agent_ptr_or(ctx, AGENT_PTR_READ_EPOCH, &absent);
    let blk = ctx.block();
    let now = blk.ptrtoint(&now, I64);
    let epoch_at = blk.gep(I8, &site, &[(I64, "8")]);
    let epoch = blk.load(I64, &epoch_at);
    let valid = blk.icmp_eq(I64, &now, &epoch);
    blk.cond_br(&valid, &load_l, &keep_l);

    ctx.current_block = load;
    let blk = ctx.block();
    let place_at = blk.gep(I8, &site, &[(I64, "16")]);
    let mut place = blk.load(I64, &place_at);
    if READ_CACHE & READ_CACHE_OWN != 0 {
        let mask_at = blk.gep(I8, &site, &[(I64, "24")]);
        let mask = blk.load(I64, &mask_at);
        let handle = crate::expr::receiver_range::emit_handle(blk, recv);
        let base = blk.and(I64, &handle, &mask);
        place = blk.add(I64, &place, &base);
    }
    let place = blk.inttoptr(I64, &place);
    let hit = blk.load(DOUBLE, &place);
    let hit_bits = blk.bitcast_double_to_i64(&hit);
    let present = blk.icmp_ne(I64, &hit_bits, crate::nanbox::TAG_HOLE_I64);
    let hit_end = blk.label.clone();
    blk.cond_br(&present, &done_l, &keep_l);

    ctx.current_block = keep;
    let mut with_site = args.to_vec();
    with_site.push((PTR, site.as_str()));
    let learned = ctx.block().call(DOUBLE, "perry_probe_get_keep", &with_site);
    let keep_end = ctx.block().label.clone();
    ctx.block().br(&done_l);

    ctx.current_block = plain;
    let probed = ctx.block().call(DOUBLE, "perry_probe_get", args);
    let plain_end = ctx.block().label.clone();
    ctx.block().br(&done_l);

    ctx.current_block = done;
    ctx.block().phi(
        DOUBLE,
        &[
            (&hit, &hit_end),
            (&learned, &keep_end),
            (&probed, &plain_end),
        ],
    )
}
