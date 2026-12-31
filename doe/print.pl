undef $/; $_ = <STDIN>;
s/spill_slot\(&\*r, keys, pos\)\.map_or\(NO_LOAD, \|slot\| SPILL_LOAD \| slot\)/{ let s = spill_slot(&*r, keys, pos); if s.is_some() { eprintln!("REACHED count={} live={} bound={} gen={:x} kind={:?} proto={:x} pos={pos} class={}", (*r).logical_key_count, (*r).live_inline_slot_count, (*r).position_bound_raw(), (*r).semantic_generation, (*r).object_kind(), (*r).proto_id, (*o).class_id); } s.map_or(NO_LOAD, |slot| SPILL_LOAD | slot) }/ or die "nothing replaced";
print;
