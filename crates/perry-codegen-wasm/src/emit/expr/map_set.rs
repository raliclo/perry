//! Map and Set HIR-level operations.
//!
//! Mechanically extracted from emit/expr.rs (#1102 follow-up split).
//! See `mod.rs` for the dispatcher that calls each `try_emit_expr_*`.

use super::*;

impl<'a> FuncEmitCtx<'a> {
    /// `map.<method>(args)` through `map_call` (`__mapMethod` in the runtime).
    fn emit_map_method(&mut self, func: &mut Function, method: &str, map: &Expr, args: &[&Expr]) {
        let op = match method {
            "get" => 0,
            "set" => 1,
            "has" => 2,
            _ => 3,
        };
        let slots = 1 + args.len() as u32;
        self.emit_frame_begin(func, slots);
        self.emit_store_arg(func, 0, map);
        for (i, arg) in args.iter().enumerate() {
            self.emit_store_arg(func, 1 + i as u32, arg);
        }
        match self.rt().map_call {
            Some(map_call) => self.emit_map_call(func, map_call, op),
            // The module does not import `map_call`: the method's own bridge.
            None => self.emit_memcall(func, &format!("map_{method}"), slots),
        }
    }

    /// Records a `const` whose initializer constructs a Map (`new Map(...)` reads the
    /// host global, see perry-hir `global_property_new_dynamic`), so the calls on it
    /// below take the Map bridges. HIR folds a receiver *declared* `Map<K, V>` itself.
    pub(in crate::emit) fn note_map_binding(
        &mut self,
        id: LocalId,
        mutable: bool,
        init: Option<&Expr>,
    ) {
        let constructs_map = match init {
            Some(Expr::MapNew | Expr::MapNewFromArray(_)) => true,
            Some(Expr::NewDynamic { callee, .. }) => matches!(
                callee.as_ref(),
                Expr::PropertyGet { object, property, .. }
                    if property == "Map"
                        && matches!(object.as_ref(), Expr::GlobalGet(g) if !self.emitter.global_map.contains_key(g))
            ),
            _ => false,
        };
        if constructs_map && !mutable {
            self.map_bindings.insert(id);
        }
    }

    /// `m.get(k)`, `m.set(k, v)`, `m.has(k)`, `m.delete(k)` and `m.size` on a binding
    /// `note_map_binding` recorded, through the bridges the folded nodes use. A call with
    /// any other argument count keeps the generic path, which passes every argument on.
    pub(super) fn try_emit_map_binding_member(&mut self, func: &mut Function, expr: &Expr) -> bool {
        let is_map = |e: &Expr| matches!(e, Expr::LocalGet(id) if self.map_bindings.contains(id));
        match expr {
            Expr::Call { callee, args, .. } => {
                let Expr::PropertyGet {
                    object, property, ..
                } = callee.as_ref()
                else {
                    return false;
                };
                if !is_map(object) {
                    return false;
                }
                let method = match (property.as_str(), args.len()) {
                    ("get", 1) => "get",
                    ("has", 1) => "has",
                    ("delete", 1) => "delete",
                    ("set", 2) => "set",
                    _ => return false,
                };
                let args: Vec<&Expr> = args.iter().collect();
                self.emit_map_method(func, method, object, &args);
                true
            }
            Expr::PropertyGet {
                object, property, ..
            } if property == "size" && is_map(object) => {
                self.emit_frame_begin(func, 1);
                self.emit_store_arg(func, 0, object);
                self.emit_memcall(func, "map_size", 1);
                true
            }
            _ => false,
        }
    }

    /// The condition of `if (m.has(k))` as an i32. The bridge answers a boolean, which
    /// is tested inline; only another value (an override's result) takes `is_truthy`.
    pub(in crate::emit) fn try_emit_map_has_test(
        &mut self,
        func: &mut Function,
        cond: &Expr,
    ) -> bool {
        let is_has = match cond {
            Expr::MapHas { .. } => true,
            Expr::Call { callee, args, .. } => {
                args.len() == 1
                    && matches!(callee.as_ref(), Expr::PropertyGet { object, property, .. }
                        if property == "has"
                            && matches!(object.as_ref(), Expr::LocalGet(id) if self.map_bindings.contains(id)))
            }
            _ => false,
        };
        if !is_has {
            return false;
        }
        self.emit_expr(func, cond);
        func.instruction(&Instruction::LocalTee(self.temp_local));
        func.instruction(&Instruction::I64Const(TAG_TRUE as i64));
        func.instruction(&Instruction::I64Eq);
        func.instruction(&Instruction::If(wasm_encoder::BlockType::Result(
            ValType::I32,
        )));
        self.block_depth += 1;
        func.instruction(&Instruction::I32Const(1));
        func.instruction(&Instruction::Else);
        func.instruction(&Instruction::LocalGet(self.temp_local));
        func.instruction(&Instruction::I64Const(TAG_FALSE as i64));
        func.instruction(&Instruction::I64Eq);
        func.instruction(&Instruction::If(wasm_encoder::BlockType::Result(
            ValType::I32,
        )));
        self.block_depth += 1;
        func.instruction(&Instruction::I32Const(0));
        func.instruction(&Instruction::Else);
        self.emit_frame_begin(func, 1);
        self.emit_slot_addr(func, 0);
        func.instruction(&Instruction::LocalGet(self.temp_local));
        func.instruction(&Instruction::I64Store(wasm_encoder::MemArg {
            offset: 0,
            align: 3,
            memory_index: 0,
        }));
        self.emit_memcall_i32(func, "is_truthy", 1);
        func.instruction(&Instruction::End);
        self.block_depth -= 1;
        func.instruction(&Instruction::End);
        self.block_depth -= 1;
        true
    }

    pub(super) fn try_emit_expr_map_set(&mut self, func: &mut Function, expr: &Expr) -> bool {
        match expr {
            Expr::MapNew => {
                self.emit_frame_begin(func, 0);
                self.emit_memcall(func, "map_new", 0);
            }
            Expr::MapNewFromArray(arr) => {
                self.emit_frame_begin(func, 1);
                self.emit_store_arg(func, 0, arr);
                self.emit_memcall(func, "map_new_from_array", 1);
            }
            // Each is the method call it stands for, in one bridge (`map_call`):
            // `set` yields what the method returned
            // (the map, for chaining) and `delete` whether the entry was there.
            Expr::MapSet { map, key, value } => {
                self.emit_map_method(func, "set", map, &[key, value])
            }
            Expr::MapGet { map, key } => self.emit_map_method(func, "get", map, &[key]),
            Expr::MapHas { map, key } => self.emit_map_method(func, "has", map, &[key]),
            Expr::MapDelete { map, key } => self.emit_map_method(func, "delete", map, &[key]),
            Expr::MapSize(map) => {
                self.emit_frame_begin(func, 1);
                self.emit_store_arg(func, 0, map);
                self.emit_memcall(func, "map_size", 1);
            }
            Expr::MapClear(map) => {
                self.emit_frame_begin(func, 1);
                self.emit_store_arg(func, 0, map);
                self.emit_memcall_void(func, "map_clear", 1);
                func.instruction(&Instruction::I64Const(TAG_UNDEFINED as i64));
            }
            Expr::MapEntries(map) => {
                self.emit_frame_begin(func, 1);
                self.emit_store_arg(func, 0, map);
                self.emit_memcall(func, "map_entries", 1);
            }
            Expr::MapKeys(map) => {
                self.emit_frame_begin(func, 1);
                self.emit_store_arg(func, 0, map);
                self.emit_memcall(func, "map_keys", 1);
            }
            Expr::MapValues(map) => {
                self.emit_frame_begin(func, 1);
                self.emit_store_arg(func, 0, map);
                self.emit_memcall(func, "map_values", 1);
            }

            // --- Set ---
            Expr::SetNew => {
                self.emit_frame_begin(func, 0);
                self.emit_memcall(func, "set_new", 0);
            }
            Expr::SetNewFromArray(arr) => {
                self.emit_frame_begin(func, 1);
                self.emit_store_arg(func, 0, arr);
                self.emit_memcall(func, "set_new_from_array", 1);
            }
            Expr::SetAdd { set_id, value } => {
                self.emit_local_or_global_get(func, set_id);
                self.emit_frame_begin(func, 2);
                func.instruction(&Instruction::LocalSet(self.temp_local));
                self.emit_slot_addr(func, 0);
                func.instruction(&Instruction::LocalGet(self.temp_local));
                func.instruction(&Instruction::I64Store(wasm_encoder::MemArg {
                    offset: 0,
                    align: 3,
                    memory_index: 0,
                }));
                self.emit_store_arg(func, 1, value);
                self.emit_memcall_void(func, "set_add", 2);
                // void, push set back
                self.emit_local_or_global_get(func, set_id);
            }
            Expr::SetHas { set, value } => {
                self.emit_frame_begin(func, 2);
                self.emit_store_arg(func, 0, set);
                self.emit_store_arg(func, 1, value);
                self.emit_memcall_i32(func, "set_has", 2);
                func.instruction(&Instruction::If(wasm_encoder::BlockType::Result(
                    ValType::I64,
                )));
                func.instruction(&Instruction::I64Const(TAG_TRUE as i64));
                func.instruction(&Instruction::Else);
                func.instruction(&Instruction::I64Const(TAG_FALSE as i64));
                func.instruction(&Instruction::End);
            }
            Expr::SetDelete { set, value } => {
                self.emit_frame_begin(func, 2);
                self.emit_store_arg(func, 0, set);
                self.emit_store_arg(func, 1, value);
                self.emit_memcall_void(func, "set_delete", 2);
                func.instruction(&Instruction::I64Const(TAG_TRUE as i64));
            }
            Expr::SetSize(set) => {
                self.emit_frame_begin(func, 1);
                self.emit_store_arg(func, 0, set);
                self.emit_memcall(func, "set_size", 1);
            }
            Expr::SetClear(set) => {
                self.emit_frame_begin(func, 1);
                self.emit_store_arg(func, 0, set);
                self.emit_memcall_void(func, "set_clear", 1);
                func.instruction(&Instruction::I64Const(TAG_UNDEFINED as i64));
            }
            Expr::SetValues(set) => {
                self.emit_frame_begin(func, 1);
                self.emit_store_arg(func, 0, set);
                self.emit_memcall(func, "set_values", 1);
            }
            // The Set/Map `for...of` fast path reads the slot its cursor names (see the
            // `js_*_cursor_next` arm in `calls.rs`).
            Expr::SetValueAt { set: coll, idx }
            | Expr::MapEntryKeyAt { map: coll, idx }
            | Expr::MapEntryValueAt { map: coll, idx } => {
                let bridge = match expr {
                    Expr::SetValueAt { .. } => "set_value_at",
                    Expr::MapEntryKeyAt { .. } => "map_entry_key_at",
                    _ => "map_entry_value_at",
                };
                self.emit_frame_begin(func, 2);
                self.emit_store_arg(func, 0, coll);
                self.emit_store_arg(func, 1, idx);
                self.emit_memcall(func, bridge, 2);
            }

            // --- Date ---
            // WASM target only handles the 0/1-arg forms. The multi-arg
            // `new Date(year, month, ...)` form (used by dayjs) is not
            // supported on this target; we pass the first arg only.
            _ => return false,
        }
        true
    }
}
