//! The `__perry_runtime` iterator-record intrinsics the HIR lowers `for...of` and
//! array destructuring to (contract: `perry-hir/src/iterator_record.rs`), the
//! `requireObjectCoercible` check that opens every object pattern, and the
//! iteration nodes beside them. The runtime side is the `rt_*` bridges.

use super::*;

/// Intrinsics that evaluate every argument once, in order: one bridge each.
pub(in crate::emit) const EAGER: &[&str] = &[
    "arrayRecordNeedsIterator",
    "arrayRecordLength",
    "arrayRecordLiteral",
    "arrayRecordClose",
    "arrayRecordCloseAbsent",
    "iteratorNextMethod",
    "iteratorStepOutput",
    "iteratorCloseIfNotDone",
    "iteratorCloseOnThrow",
    "iteratorRestAppend",
    "iteratorRestToArray",
    "typedArrayForOfAdmits",
];

impl<'a> FuncEmitCtx<'a> {
    pub(super) fn try_emit_expr_iterator_records(
        &mut self,
        func: &mut Function,
        expr: &Expr,
    ) -> bool {
        match expr {
            Expr::NativeMethodCall {
                module,
                method,
                args,
                object: None,
                ..
            } if module == "__perry_runtime" => self.emit_runtime_intrinsic(func, method, args),
            Expr::GetIterator(value) => {
                self.emit_bridge(func, "rt_getIterator", std::slice::from_ref(&**value));
                true
            }
            Expr::GetAsyncIterator(value) => {
                self.emit_bridge(func, "rt_getAsyncIterator", std::slice::from_ref(&**value));
                true
            }
            // How a step of a lowered async generator ends: the operand is awaited, or is
            // the request's iterator result (`async_generator_new` in wasm_runtime.js).
            Expr::AsyncStepChain { value, .. } => {
                self.emit_bridge(
                    func,
                    "async_generator_await",
                    std::slice::from_ref(&**value),
                );
                true
            }
            Expr::AsyncStepDone { value, .. } => {
                self.emit_bridge(func, "async_generator_done", std::slice::from_ref(&**value));
                true
            }
            Expr::IteratorToArray(value) | Expr::ForOfToArray(value) => {
                self.emit_bridge(func, "rt_iterableToArray", std::slice::from_ref(&**value));
                true
            }
            Expr::ArrayIterationPatched => {
                self.emit_bridge(func, "rt_arrayIterationPatched", &[]);
                true
            }
            _ => false,
        }
    }

    fn emit_runtime_intrinsic(&mut self, func: &mut Function, method: &str, args: &[Expr]) -> bool {
        match (method, args) {
            // The mode-selected forms run only the arm their mode picks: in the array
            // arm `stepCall` would call an undefined `next`, and `elem` must not index
            // an iterator.
            ("arrayRecordForValue", [mode, proto_value, elem]) => {
                self.emit_select(
                    func,
                    mode,
                    |ctx, func| ctx.emit_expr(func, proto_value),
                    |ctx, func| ctx.emit_expr(func, elem),
                );
            }
            ("arrayRecordForUpdate", [mode, update]) => {
                self.emit_select(
                    func,
                    mode,
                    |ctx, func| ctx.emit_expr(func, &Expr::Number(0.0)),
                    |ctx, func| ctx.emit_expr(func, update),
                );
            }
            ("arrayRecordForBound", [mode, len, idx, step_call, state_set]) => {
                self.emit_expr(func, state_set);
                func.instruction(&Instruction::Drop);
                let protocol = |ctx: &mut Self, func: &mut Function| {
                    ctx.emit_select(
                        func,
                        step_call,
                        |ctx, func| ctx.emit_expr(func, idx),
                        |ctx, func| ctx.emit_expr(func, &Expr::Number(f64::INFINITY)),
                    )
                };
                self.emit_select(func, mode, protocol, |ctx, func| ctx.emit_expr(func, len));
            }
            // The cursor; an array pattern's pull also names its literal position, which
            // only the analyses read.
            ("arrayRecordIndex", [value, ..]) => self.emit_expr(func, value),
            // `(source, payload := ..., source := undefined)`: the payload write is the
            // value; `source` only names the binding the last operand clears.
            ("arrayRecordPayload", [_source, payload, clear]) => {
                self.emit_expr(func, payload);
                self.emit_expr(func, clear);
                func.instruction(&Instruction::Drop);
            }
            // The step runs before its output operand, which reads what it produced.
            ("iteratorStep", [iter, next, output, read @ ..]) => {
                let read = read.first().cloned().unwrap_or(Expr::Bool(true));
                self.emit_bridge(func, "rt_iteratorStep", &[iter.clone(), next.clone(), read]);
                self.emit_expr(func, output);
                func.instruction(&Instruction::Drop);
            }
            // The source of an object pattern, or a TypeError for a nullish one. The
            // second operand is a source offset for native `--debug-symbols` only.
            // Only a nullish source reaches the bridge, which throws.
            ("requireObjectCoercible", [value, ..]) => {
                self.emit_expr(func, value);
                func.instruction(&Instruction::LocalTee(self.temp_local));
                func.instruction(&Instruction::I64Const(TAG_UNDEFINED as i64));
                func.instruction(&Instruction::I64Eq);
                func.instruction(&Instruction::LocalGet(self.temp_local));
                func.instruction(&Instruction::I64Const(TAG_NULL as i64));
                func.instruction(&Instruction::I64Eq);
                func.instruction(&Instruction::I32Or);
                func.instruction(&Instruction::If(wasm_encoder::BlockType::Result(
                    ValType::I64,
                )));
                self.block_depth += 1;
                self.emit_frame_begin(func, 1);
                self.emit_slot_addr(func, 0);
                func.instruction(&Instruction::LocalGet(self.temp_local));
                func.instruction(&Instruction::I64Store(wasm_encoder::MemArg {
                    offset: 0,
                    align: 3,
                    memory_index: 0,
                }));
                self.emit_memcall(func, "rt_requireObjectCoercible", 1);
                func.instruction(&Instruction::Else);
                func.instruction(&Instruction::LocalGet(self.temp_local));
                self.block_depth -= 1;
                func.instruction(&Instruction::End);
            }
            (name, args) if EAGER.contains(&name) => {
                self.emit_bridge(func, &format!("rt_{name}"), args);
            }
            _ => return false,
        }
        true
    }

    /// Pushes `condition` as an i32. A record mode is `x === true`, tested on its bits,
    /// so the per-element path calls no bridge for it.
    fn emit_condition(&mut self, func: &mut Function, condition: &Expr) {
        match condition {
            Expr::Compare {
                op: CompareOp::Eq,
                left,
                right,
                ..
            } if matches!(right.as_ref(), Expr::Bool(true)) => {
                self.emit_expr(func, left);
                func.instruction(&Instruction::I64Const(TAG_TRUE as i64));
                func.instruction(&Instruction::I64Eq);
            }
            _ => {
                self.emit_expr(func, condition);
                func.instruction(&Instruction::Call(self.emitter.inline_ops.is_truthy));
            }
        }
    }

    fn emit_select(
        &mut self,
        func: &mut Function,
        condition: &Expr,
        then_arm: impl FnOnce(&mut Self, &mut Function),
        else_arm: impl FnOnce(&mut Self, &mut Function),
    ) {
        self.emit_condition(func, condition);
        func.instruction(&Instruction::If(wasm_encoder::BlockType::Result(
            ValType::I64,
        )));
        self.block_depth += 1;
        then_arm(self, func);
        func.instruction(&Instruction::Else);
        else_arm(self, func);
        self.block_depth -= 1;
        func.instruction(&Instruction::End);
    }

    fn emit_bridge(&mut self, func: &mut Function, bridge: &str, args: &[Expr]) {
        let count = args.len() as u32;
        self.emit_frame_begin(func, count);
        for (slot, arg) in args.iter().enumerate() {
            self.emit_store_arg(func, slot as u32, arg);
        }
        self.emit_memcall(func, bridge, count);
    }
}

/// An array binding pattern on a shared array record whose element bindings run no
/// code: `const` identifiers, holes, and a `const` rest identifier
/// (`perry-hir/src/destructuring/pattern_binding.rs`, no completion handler).
struct ArrayTake<'s> {
    source: LocalId,
    /// Pattern positions before any rest element.
    count: u32,
    rest: bool,
    /// Each binding with its position; the rest binding's position is `count`.
    bindings: Vec<(u32, LocalId)>,
    /// The record's statements, from its entry proof through its close.
    record: &'s [Stmt],
}

fn runtime_args<'e>(expr: &'e Expr, name: &str) -> Option<&'e [Expr]> {
    match expr {
        Expr::NativeMethodCall {
            module,
            method,
            args,
            object: None,
            ..
        } if module == "__perry_runtime" && method == name => Some(args),
        _ => None,
    }
}

/// `local === true`, the record's Boolean tests.
fn tests_true(expr: &Expr, local: LocalId) -> bool {
    matches!(expr, Expr::Compare { op: CompareOp::Eq, left, right, .. }
        if matches!(**left, Expr::LocalGet(id) if id == local)
            && matches!(**right, Expr::Bool(true)))
}

fn binding(stmt: Option<&Stmt>, value: LocalId) -> Option<LocalId> {
    match stmt? {
        Stmt::Let {
            id,
            mutable: false,
            init: Some(Expr::LocalGet(read)),
            ..
        } if *read == value => Some(*id),
        _ => None,
    }
}

/// The array pattern whose record starts `stmts`, when its bindings are all `const`
/// identifiers (or holes) bound straight from the pulled values.
fn match_array_take(stmts: &[Stmt]) -> Option<ArrayTake<'_>> {
    let Some(Stmt::Let {
        id: use_iter,
        init: Some(entry),
        ..
    }) = stmts.first()
    else {
        return None;
    };
    let source = match runtime_args(entry, "arrayRecordNeedsIterator")?.first()? {
        Expr::LocalSet(id, value) if matches!(**value, Expr::LocalGet(read) if read == *id) => *id,
        _ => return None,
    };
    let [Stmt::Let {
        init: Some(cursor), ..
    }, Stmt::Let {
        id: iter,
        init: Some(payload),
        ..
    }, Stmt::Let { .. }, Stmt::Let {
        id: done,
        init: Some(Expr::Bool(false)),
        ..
    }, ..] = &stmts[1..]
    else {
        return None;
    };
    runtime_args(cursor, "arrayRecordIndex")?;
    if !matches!(runtime_args(payload, "arrayRecordPayload")?.first(), Some(Expr::LocalGet(id)) if *id == source)
    {
        return None;
    }
    let (use_iter, iter, done) = (*use_iter, *iter, *done);
    let mut at = 5;
    let mut count = 0;
    let mut rest = false;
    let mut bindings = Vec::new();
    loop {
        match &stmts[at..] {
            // `let v; if (done) v = undefined; else <step>` and its binding, if not a hole.
            [Stmt::Let {
                id: value,
                init: Some(Expr::Undefined),
                ..
            }, Stmt::If {
                condition,
                then_branch,
                else_branch: Some(step),
            }, ..]
                if !rest
                    && tests_true(condition, done)
                    && matches!(then_branch.as_slice(), [Stmt::Expr(Expr::LocalSet(id, _))] if id == value)
                    && matches!(step.as_slice(), [Stmt::Let { init: Some(Expr::Conditional { condition, .. }), .. }, Stmt::If { .. }]
                        if tests_true(condition, use_iter)) =>
            {
                at += 2;
                if let Some(id) = binding(stmts.get(at), *value) {
                    bindings.push((count, id));
                    at += 1;
                }
                count += 1;
            }
            // `let r = []; let v; if (done) {} else <drain>; done = true;` and its binding.
            [Stmt::Let {
                id: array,
                init: Some(Expr::Array(elements, _)),
                ..
            }, Stmt::Let {
                init: Some(Expr::Undefined),
                ..
            }, Stmt::If {
                condition,
                then_branch,
                else_branch: Some(drain),
            }, Stmt::Expr(Expr::LocalSet(marked, _)), ..]
                if !rest
                    && elements.is_empty()
                    && tests_true(condition, done)
                    && then_branch.is_empty()
                    && matches!(drain.as_slice(), [Stmt::While { .. }])
                    && *marked == done =>
            {
                bindings.push((count, binding(stmts.get(at + 4), *array)?));
                rest = true;
                at += 5;
            }
            [Stmt::Expr(Expr::Conditional {
                condition,
                then_expr,
                else_expr,
                ..
            }), ..]
                if tests_true(condition, use_iter) =>
            {
                runtime_args(then_expr, "iteratorCloseIfNotDone")?;
                if !matches!(runtime_args(else_expr, "arrayRecordClose")?.first(), Some(Expr::LocalGet(id)) if *id == iter)
                {
                    return None;
                }
                return Some(ArrayTake {
                    source,
                    count,
                    rest,
                    bindings,
                    record: &stmts[..=at],
                });
            }
            _ => return None,
        }
    }
}

impl<'a> FuncEmitCtx<'a> {
    /// Emits the array pattern that starts `stmts` as one `rt_arrayRecordTake` bridge,
    /// returning how many statements it covers. The bridge runs the record's steps,
    /// Gets and close in their order and hands back every value at once. Bindings are
    /// then written after every Get instead of between them, which no code can tell
    /// apart: each is a `const` in a plain WASM local, out of reach of a getter, and an
    /// abrupt Get leaves its scope. A source that needs the iterator protocol runs the
    /// record's own statements.
    pub(in crate::emit) fn try_emit_array_take(
        &mut self,
        func: &mut Function,
        stmts: &[Stmt],
        returning: bool,
    ) -> Option<usize> {
        let take = match_array_take(stmts)?;
        let mod_idx = self.emitter.current_mod_idx;
        let targets = take
            .bindings
            .iter()
            .map(|(position, id)| {
                if self.is_boxed(id)
                    || self.scoped_temp_ids.contains(id)
                    || self
                        .emitter
                        .module_let_globals
                        .contains_key(&(mod_idx, *id))
                {
                    return None;
                }
                self.local_map.get(id).map(|&local| (*position, local))
            })
            .collect::<Option<Vec<_>>>()?;
        let mem = |offset| wasm_encoder::MemArg {
            offset,
            align: 3,
            memory_index: 0,
        };
        // The bridge writes the values over its own argument slots.
        self.emit_frame_begin(func, (take.count + u32::from(take.rest)).max(4));
        self.emit_store_arg(func, 0, &Expr::LocalGet(take.source));
        self.emit_store_const(func, 1, f64::from(take.count));
        self.emit_store_const(func, 2, f64::from(u8::from(take.rest)));
        self.emit_slot_addr(func, 3);
        self.emit_slot_addr(func, 0);
        func.instruction(&Instruction::F64ConvertI32U);
        func.instruction(&Instruction::I64ReinterpretF64);
        func.instruction(&Instruction::I64Store(mem(0)));
        self.emit_memcall_i32(func, "rt_arrayRecordTake", 4);
        func.instruction(&Instruction::If(wasm_encoder::BlockType::Empty));
        self.block_depth += 1;
        // The closed frame's slots start at the restored stack pointer.
        for (position, local) in targets {
            func.instruction(&Instruction::GlobalGet(self.emitter.nan_temp_global));
            func.instruction(&Instruction::I64Load(mem(u64::from(position) * 8)));
            func.instruction(&Instruction::LocalSet(local));
        }
        self.emit_stmt(
            func,
            &Stmt::Expr(Expr::LocalSet(take.source, Box::new(Expr::Undefined))),
            returning,
        );
        func.instruction(&Instruction::Else);
        for stmt in take.record {
            self.emit_stmt(func, stmt, returning);
        }
        self.block_depth -= 1;
        func.instruction(&Instruction::End);
        Some(take.record.len())
    }
}
