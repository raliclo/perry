//! Math.* operations (floor/ceil/abs/sqrt/round/pow/min/max/random/trig/hyperbolic/log/etc.) and Date.now.
//!
//! Mechanically extracted from emit/expr.rs (#1102 follow-up split).
//! See `mod.rs` for the dispatcher that calls each `try_emit_expr_*`.

use super::*;

impl<'a> FuncEmitCtx<'a> {
    pub(super) fn try_emit_expr_math(&mut self, func: &mut Function, expr: &Expr) -> bool {
        match expr {
            Expr::MathFloor(x) => {
                let op = NumericOp::f64(Instruction::F64Floor);
                self.emit_guarded_numeric(func, &[x], "math_floor", op);
            }
            Expr::MathCeil(x) => {
                let op = NumericOp::f64(Instruction::F64Ceil);
                self.emit_guarded_numeric(func, &[x], "math_ceil", op);
            }
            Expr::MathAbs(x) => {
                let op = NumericOp::f64(Instruction::F64Abs);
                self.emit_guarded_numeric(func, &[x], "math_abs", op);
            }
            Expr::MathSqrt(x) => {
                let op = NumericOp::f64(Instruction::F64Sqrt);
                self.emit_guarded_numeric(func, &[x], "math_sqrt", op);
            }
            // Not `f64.nearest`: that rounds a tie to even (2.5 → 2), and Math.round rounds
            // it toward +∞ (2.5 → 3, -2.5 → -2). With r = ceil(x), the result is r - 1 when
            // x < r - 0.5 and r otherwise; r - 0.5 is exact wherever x can lie below it.
            Expr::MathRound(x) => self.emit_number_unary(func, x, "math_round", |ctx, func| {
                ctx.emit_number_operand(func, ctx.temp_local);
                func.instruction(&Instruction::F64Ceil);
                func.instruction(&Instruction::I64ReinterpretF64);
                func.instruction(&Instruction::LocalSet(ctx.temp_store_local));
                ctx.emit_number_operand(func, ctx.temp_store_local);
                func.instruction(&f64_const(1.0));
                func.instruction(&Instruction::F64Sub);
                ctx.emit_number_operand(func, ctx.temp_store_local);
                ctx.emit_number_operand(func, ctx.temp_store_local);
                func.instruction(&f64_const(0.5));
                func.instruction(&Instruction::F64Sub);
                ctx.emit_number_operand(func, ctx.temp_local);
                func.instruction(&Instruction::F64Gt);
                func.instruction(&Instruction::Select);
            }),
            Expr::MathTrunc(x) => self.emit_number_unary(func, x, "math_trunc", |ctx, func| {
                ctx.emit_number_operand(func, ctx.temp_local);
                func.instruction(&Instruction::F64Trunc);
            }),
            // x > 0 ? 1 : x < 0 ? -1 : x, which keeps -0 and NaN.
            Expr::MathSign(x) => self.emit_number_unary(func, x, "math_sign", |ctx, func| {
                func.instruction(&f64_const(1.0));
                func.instruction(&f64_const(-1.0));
                ctx.emit_number_operand(func, ctx.temp_local);
                ctx.emit_number_operand(func, ctx.temp_local);
                func.instruction(&f64_const(0.0));
                func.instruction(&Instruction::F64Lt);
                func.instruction(&Instruction::Select);
                ctx.emit_number_operand(func, ctx.temp_local);
                func.instruction(&f64_const(0.0));
                func.instruction(&Instruction::F64Gt);
                func.instruction(&Instruction::Select);
            }),
            Expr::MathPow(base, exp) => {
                self.emit_number_binary_import(func, base, exp, "math_pow", "num_pow")
            }
            // Two numbers compare inline. Any other operand goes through the bridge, which
            // converts both with ToNumber as `Math.min` / `Math.max` do.
            Expr::MathMin(args) | Expr::MathMax(args) if args.len() == 2 => {
                let (op, bridge) = if matches!(expr, Expr::MathMin(_)) {
                    (Instruction::F64Min, "math_min")
                } else {
                    (Instruction::F64Max, "math_max")
                };
                self.emit_expr(func, &args[0]);
                self.emit_expr(func, &args[1]);
                func.instruction(&Instruction::LocalSet(self.temp_store_local));
                func.instruction(&Instruction::LocalSet(self.temp_local));
                // A NaN-boxed tag (undefined, null, a boolean, a string, a pointer, an
                // int32) has its top 14 bits set; a number, NaN included, does not.
                for local in [self.temp_local, self.temp_store_local] {
                    func.instruction(&Instruction::LocalGet(local));
                    func.instruction(&Instruction::I64Const(50));
                    func.instruction(&Instruction::I64ShrU);
                    func.instruction(&Instruction::I64Const(0x1FFF));
                    func.instruction(&Instruction::I64Ne);
                }
                func.instruction(&Instruction::I32And);
                func.instruction(&Instruction::If(wasm_encoder::BlockType::Result(
                    ValType::I64,
                )));
                self.block_depth += 1;
                func.instruction(&Instruction::LocalGet(self.temp_local));
                func.instruction(&Instruction::F64ReinterpretI64);
                func.instruction(&Instruction::LocalGet(self.temp_store_local));
                func.instruction(&Instruction::F64ReinterpretI64);
                func.instruction(&op);
                func.instruction(&Instruction::I64ReinterpretF64);
                func.instruction(&Instruction::Else);
                self.emit_frame_begin(func, 2);
                for (slot, local) in [(0, self.temp_local), (1, self.temp_store_local)] {
                    self.emit_slot_addr(func, slot);
                    func.instruction(&Instruction::LocalGet(local));
                    func.instruction(&Instruction::I64Store(wasm_encoder::MemArg {
                        offset: 0,
                        align: 3,
                        memory_index: 0,
                    }));
                }
                self.emit_memcall(func, bridge, 2);
                self.block_depth -= 1;
                func.instruction(&Instruction::End);
            }
            // `Math.min(...xs)` / `Math.max(...xs)`, the one-spread form HIR keeps compact.
            Expr::MathMinSpread(src) | Expr::MathMaxSpread(src) => {
                let bridge = if matches!(expr, Expr::MathMinSpread(_)) {
                    "math_min_spread"
                } else {
                    "math_max_spread"
                };
                self.emit_frame_begin(func, 1);
                self.emit_store_arg(func, 0, src);
                self.emit_memcall(func, bridge, 1);
            }
            Expr::MathRandom => {
                self.emit_frame_begin(func, 0);
                self.emit_memcall(func, "math_random", 0);
            }

            Expr::MathLog(x) => self.emit_number_unary_import(func, x, "math_log", "num_log"),
            Expr::MathLog2(x) => self.emit_number_unary_import(func, x, "math_log2", "num_log2"),
            Expr::MathLog10(x) => self.emit_number_unary_import(func, x, "math_log10", "num_log10"),
            Expr::MathSin(x) => self.emit_number_unary_import(func, x, "math_sin", "num_sin"),
            Expr::MathCos(x) => self.emit_number_unary_import(func, x, "math_cos", "num_cos"),
            Expr::MathTan(x) => self.emit_number_unary_import(func, x, "math_tan", "num_tan"),
            Expr::MathAsin(x) => self.emit_number_unary_import(func, x, "math_asin", "num_asin"),
            Expr::MathAcos(x) => self.emit_number_unary_import(func, x, "math_acos", "num_acos"),
            Expr::MathAtan(x) => self.emit_number_unary_import(func, x, "math_atan", "num_atan"),
            Expr::MathAtan2(y, x) => {
                self.emit_number_binary_import(func, y, x, "math_atan2", "num_atan2")
            }
            Expr::MathSinh(x) => self.emit_number_unary_import(func, x, "math_sinh", "num_sinh"),
            Expr::MathCosh(x) => self.emit_number_unary_import(func, x, "math_cosh", "num_cosh"),
            Expr::MathTanh(x) => self.emit_number_unary_import(func, x, "math_tanh", "num_tanh"),
            Expr::MathAsinh(x) => self.emit_number_unary_import(func, x, "math_asinh", "num_asinh"),
            Expr::MathAcosh(x) => self.emit_number_unary_import(func, x, "math_acosh", "num_acosh"),
            Expr::MathAtanh(x) => self.emit_number_unary_import(func, x, "math_atanh", "num_atanh"),
            Expr::MathCbrt(x) => self.emit_number_unary_import(func, x, "math_cbrt", "num_cbrt"),
            Expr::MathExp(x) => self.emit_number_unary_import(func, x, "math_exp", "num_exp"),
            Expr::MathExpm1(x) => self.emit_number_unary_import(func, x, "math_expm1", "num_expm1"),
            Expr::MathLog1p(x) => self.emit_number_unary_import(func, x, "math_log1p", "num_log1p"),
            Expr::MathFround(x) => self.emit_number_unary(func, x, "math_fround", |ctx, func| {
                ctx.emit_number_operand(func, ctx.temp_local);
                func.instruction(&Instruction::F32DemoteF64);
                func.instruction(&Instruction::F64PromoteF32);
            }),
            Expr::MathClz32(x) => self.emit_number_unary_import(func, x, "math_clz32", "num_clz32"),
            Expr::MathHypot(args) if args.len() == 2 => {
                self.emit_number_binary_import(func, &args[0], &args[1], "math_hypot", "num_hypot")
            }
            Expr::MathHypot(args) => {
                // Variadic: iteratively fold via math_hypot(acc, x)
                if let Some(first) = args.first() {
                    self.emit_expr(func, first);
                    for arg in &args[1..] {
                        self.emit_frame_begin(func, 2);
                        func.instruction(&Instruction::LocalSet(self.temp_local));
                        self.emit_slot_addr(func, 0);
                        func.instruction(&Instruction::LocalGet(self.temp_local));
                        func.instruction(&Instruction::I64Store(wasm_encoder::MemArg {
                            offset: 0,
                            align: 3,
                            memory_index: 0,
                        }));
                        self.emit_store_arg(func, 1, arg);
                        self.emit_memcall(func, "math_hypot", 2);
                    }
                } else {
                    func.instruction(&f64_const(0.0));
                    func.instruction(&Instruction::I64ReinterpretF64);
                }
            }
            Expr::MathImul(a, b) => {
                self.emit_number_binary_import(func, a, b, "math_imul", "num_imul")
            }
            // A lone argument folds from the identity so the bridge still applies ToNumber;
            // with more, the first is converted only after the second is evaluated.
            Expr::MathMin(args) | Expr::MathMax(args) => {
                let (identity, bridge) = if matches!(expr, Expr::MathMin(_)) {
                    (f64::INFINITY, "math_min")
                } else {
                    (f64::NEG_INFINITY, "math_max")
                };
                let rest = match args.split_first() {
                    Some((first, rest)) if !rest.is_empty() => {
                        self.emit_expr(func, first);
                        rest
                    }
                    _ => {
                        func.instruction(&f64_const(identity));
                        func.instruction(&Instruction::I64ReinterpretF64);
                        &args[..]
                    }
                };
                for arg in rest {
                    self.emit_frame_begin(func, 2);
                    func.instruction(&Instruction::LocalSet(self.temp_local));
                    self.emit_slot_addr(func, 0);
                    func.instruction(&Instruction::LocalGet(self.temp_local));
                    func.instruction(&Instruction::I64Store(wasm_encoder::MemArg {
                        offset: 0,
                        align: 3,
                        memory_index: 0,
                    }));
                    self.emit_store_arg(func, 1, arg);
                    self.emit_memcall(func, bridge, 2);
                }
            }

            Expr::DateNow => {
                self.emit_frame_begin(func, 0);
                self.emit_memcall(func, "date_now", 0);
            }

            _ => return false,
        }
        true
    }
}

impl<'a> FuncEmitCtx<'a> {
    /// Pushes 1 if the value bits in `local` are a number, NaN included: a NaN-boxed tag
    /// (undefined, null, a boolean, a string, a pointer, an int32, a BigInt) has its top
    /// 14 bits set, and a number does not.
    fn emit_is_number(&self, func: &mut Function, local: u32) {
        func.instruction(&Instruction::LocalGet(local));
        func.instruction(&Instruction::I64Const(50));
        func.instruction(&Instruction::I64ShrU);
        func.instruction(&Instruction::I64Const(0x1FFF));
        func.instruction(&Instruction::I64Ne);
    }

    /// Pushes the number whose bits are in `local` as an f64.
    pub(super) fn emit_number_operand(&self, func: &mut Function, local: u32) {
        func.instruction(&Instruction::LocalGet(local));
        func.instruction(&Instruction::F64ReinterpretI64);
    }

    /// `x`'s bits go to `temp_local`. A number goes to `fast`, which leaves an f64 and
    /// emits nothing that clobbers the temps it reads; any other value goes to `bridge`,
    /// which applies ToNumber (or the BigInt operation) first.
    pub(super) fn emit_number_unary(
        &mut self,
        func: &mut Function,
        x: &Expr,
        bridge: &str,
        fast: impl FnOnce(&mut Self, &mut Function),
    ) {
        self.emit_expr(func, x);
        func.instruction(&Instruction::LocalSet(self.temp_local));
        self.emit_is_number(func, self.temp_local);
        self.emit_number_or_bridge(func, bridge, &[self.temp_local], fast);
    }

    /// `a`'s bits go to `temp_local` and `b`'s to `temp_store_local`, after both are
    /// evaluated; then as `emit_number_unary`, with both operands numbers for `fast`.
    pub(super) fn emit_number_binary(
        &mut self,
        func: &mut Function,
        a: &Expr,
        b: &Expr,
        bridge: &str,
        fast: impl FnOnce(&mut Self, &mut Function),
    ) {
        self.emit_expr(func, a);
        self.emit_expr(func, b);
        func.instruction(&Instruction::LocalSet(self.temp_store_local));
        func.instruction(&Instruction::LocalSet(self.temp_local));
        self.emit_is_number(func, self.temp_local);
        self.emit_is_number(func, self.temp_store_local);
        func.instruction(&Instruction::I32And);
        let operands = [self.temp_local, self.temp_store_local];
        self.emit_number_or_bridge(func, bridge, &operands, fast);
    }

    /// `bridge(args...)` through mem_call: the operation without a `NUM_IMPORTS` entry.
    fn emit_bridge_call(&mut self, func: &mut Function, bridge: &str, args: &[&Expr]) {
        self.emit_frame_begin(func, args.len() as u32);
        for (i, arg) in args.iter().enumerate() {
            self.emit_store_arg(func, i as u32, arg);
        }
        self.emit_memcall(func, bridge, args.len() as u32);
    }

    pub(super) fn emit_number_unary_import(
        &mut self,
        func: &mut Function,
        x: &Expr,
        bridge: &str,
        import: &str,
    ) {
        let Some(idx) = self.rt().num(import) else {
            self.emit_bridge_call(func, bridge, &[x]);
            return;
        };
        self.emit_number_unary(func, x, bridge, |ctx, func| {
            ctx.emit_number_operand(func, ctx.temp_local);
            func.instruction(&Instruction::Call(idx));
        });
    }

    pub(super) fn emit_number_binary_import(
        &mut self,
        func: &mut Function,
        a: &Expr,
        b: &Expr,
        bridge: &str,
        import: &str,
    ) {
        let Some(idx) = self.rt().num(import) else {
            self.emit_bridge_call(func, bridge, &[a, b]);
            return;
        };
        self.emit_number_binary(func, a, b, bridge, |ctx, func| {
            ctx.emit_number_operand(func, ctx.temp_local);
            ctx.emit_number_operand(func, ctx.temp_store_local);
            func.instruction(&Instruction::Call(idx));
        });
    }

    /// JS `%` on two numbers. Two int32 values with a nonzero divisor take `i32.rem_s`,
    /// which is exact (and gives 0 for -2³¹ % -1); copysign then gives a zero remainder
    /// the dividend's sign. Any other pair of numbers takes the imported `%`.
    pub(super) fn emit_number_mod(&mut self, func: &mut Function, a: &Expr, b: &Expr) {
        let Some(num_mod) = self.rt().num("num_mod") else {
            self.emit_bridge_call(func, "js_mod", &[a, b]);
            return;
        };
        self.emit_number_binary(func, a, b, "js_mod", |ctx, func| {
            let (a, b, tb) = (ctx.temp_local, ctx.temp_store_local, ctx.temp_local_i32);
            for local in [a, b] {
                ctx.emit_number_operand(func, local);
                func.instruction(&Instruction::I32TruncSatF64S);
                if local == b {
                    func.instruction(&Instruction::LocalTee(tb));
                }
                func.instruction(&Instruction::F64ConvertI32S);
                ctx.emit_number_operand(func, local);
                func.instruction(&Instruction::F64Eq);
            }
            func.instruction(&Instruction::I32And);
            func.instruction(&Instruction::LocalGet(tb));
            func.instruction(&Instruction::I32Const(0));
            func.instruction(&Instruction::I32Ne);
            func.instruction(&Instruction::I32And);
            func.instruction(&Instruction::If(wasm_encoder::BlockType::Result(
                ValType::F64,
            )));
            ctx.block_depth += 1;
            ctx.emit_number_operand(func, a);
            func.instruction(&Instruction::I32TruncSatF64S);
            func.instruction(&Instruction::LocalGet(tb));
            func.instruction(&Instruction::I32RemS);
            func.instruction(&Instruction::F64ConvertI32S);
            ctx.emit_number_operand(func, a);
            func.instruction(&Instruction::F64Copysign);
            func.instruction(&Instruction::Else);
            ctx.emit_number_operand(func, a);
            ctx.emit_number_operand(func, b);
            func.instruction(&Instruction::Call(num_mod));
            ctx.block_depth -= 1;
            func.instruction(&Instruction::End);
        });
    }

    /// The branch on the `is number` flag on the stack: `fast`, or `bridge` called with
    /// the bits in `operands`.
    fn emit_number_or_bridge(
        &mut self,
        func: &mut Function,
        bridge: &str,
        operands: &[u32],
        fast: impl FnOnce(&mut Self, &mut Function),
    ) {
        func.instruction(&Instruction::If(wasm_encoder::BlockType::Result(
            ValType::I64,
        )));
        self.block_depth += 1;
        fast(self, func);
        func.instruction(&Instruction::I64ReinterpretF64);
        func.instruction(&Instruction::Else);
        self.emit_frame_begin(func, operands.len() as u32);
        for (slot, &local) in operands.iter().enumerate() {
            self.emit_slot_addr(func, slot as u32);
            func.instruction(&Instruction::LocalGet(local));
            func.instruction(&Instruction::I64Store(wasm_encoder::MemArg {
                offset: 0,
                align: 3,
                memory_index: 0,
            }));
        }
        self.emit_memcall(func, bridge, operands.len() as u32);
        self.block_depth -= 1;
        func.instruction(&Instruction::End);
    }
}
