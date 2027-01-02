//! Calls of interpreted async functions and generators.
//!
//! A suspended call is one runtime closure, the activation. Its captures are
//! JSValues: the function, the call's scope (with every slot of the program in
//! it), its receiver, and the position to go on from. The collector finds it
//! like any closure, through the promise reaction or the generator that
//! resumes it; a call that is never resumed is garbage with everything it
//! holds.

use std::cell::Cell;

use perry_parser::swc_ecma_ast as ast;

use super::expr::{call_value, eval_call, eval_call_callee, eval_expr, resolves_callee_first};
use super::interp::{self, Captures, Ctx, Flow};
use super::iterate::Iteration;
use super::steps::{DelegateMode, Label, Op, Program, Slot, Suspends, Test};
use super::{
    InterpBody, bridge, call_depth_enter, call_depth_leave, env, root_get, root_push, root_set,
    roots_len, roots_truncate,
};
use crate::closure::{ClosureHeader, JsThis};
use crate::gc::{RuntimeHandle, RuntimeHandleScope};
use crate::object::{STEP_DONE, STEP_INNER_RESULT, STEP_YIELD};
use crate::value::{TAG_FALSE, TAG_TRUE, TAG_UNDEFINED};

/// Captures 0..6 are the generator record (`global_this/generator_state.rs`):
/// started, done, sent, executing, kind of the step, prototype.
const STARTED: u32 = 0;
const DONE: u32 = 1;
const EXECUTING: u32 = 3;
const STEP_KIND: u32 = 4;
/// The closure that was called.
const CALLEE: u32 = 6;
/// The scope of the parameters and of every slot.
const SCOPE: u32 = 7;
/// The scope of the body: the same one, unless parameters run code.
const BODY_SCOPE: u32 = 8;
const THIS: u32 = 9;
/// The step the call is suspended at.
const POSITION: u32 = 10;
/// The promise the running part of the call settles.
const PROMISE: u32 = 11;
const ON_FULFILLED: u32 = 12;
const ON_REJECTED: u32 = 13;
const CAPTURES: u32 = 14;

const NOT_STARTED: f64 = -1.0;
const FINISHED: f64 = -2.0;

/// The activation, rooted.
struct Activation<'s>(RuntimeHandle<'s>);

impl<'s> Activation<'s> {
    fn root(scope: &'s RuntimeHandleScope, closure: *const ClosureHeader) -> Self {
        Self(scope.root_nanbox_f64(crate::value::js_nanbox_pointer(closure as i64)))
    }

    fn ptr(&self) -> *mut ClosureHeader {
        crate::value::js_nanbox_get_pointer(self.0.get_nanbox_f64()) as *mut ClosureHeader
    }

    fn get(&self, index: u32) -> f64 {
        f64::from_bits(crate::closure::js_closure_get_capture_bits(
            self.ptr(),
            index,
        ))
    }

    fn set(&self, index: u32, value: f64) {
        // SAFETY: a live closure with `CAPTURES` captures.
        unsafe { crate::object::js_generator_set_slot(self.ptr(), index, value.to_bits()) }
    }

    fn position(&self) -> f64 {
        self.get(POSITION)
    }

    /// Nothing runs the call again: let go of what it holds.
    fn finish(&self) {
        self.set(POSITION, FINISHED);
        for index in [SCOPE, BODY_SCOPE, THIS] {
            self.set(index, bridge::undefined());
        }
    }

    fn promise(&self) -> *mut crate::promise::Promise {
        crate::value::js_nanbox_get_pointer(self.get(PROMISE)) as *mut crate::promise::Promise
    }

    fn new_promise(&self) {
        let promise = crate::promise::js_promise_new();
        self.set(PROMISE, crate::value::js_nanbox_pointer(promise as i64));
    }
}

/// Start a call whose parameters are bound in `ctx.variable_env_idx`.
pub(super) fn start_activation(
    ctx: &Ctx,
    kind: Suspends,
    callee_idx: usize,
    body_env_idx: usize,
) -> f64 {
    let info = match kind {
        Suspends::Async => crate::fn_info!(async_private_body, 1),
        Suspends::Generator => crate::fn_info!(unwind_in_tests generator_step, 2),
        Suspends::AsyncGenerator => crate::fn_info!(async_generator_step, 2),
    };
    let closure = crate::closure::js_closure_alloc(info, CAPTURES);
    // SAFETY: a newborn closure; every capture is written before anything
    // allocates.
    unsafe {
        crate::gc::layout_mark_unknown(closure.cast());
        for index in 0..CAPTURES as usize {
            // GC_STORE_AUDIT(POINTER_FREE): a newborn's undefined initial slots.
            closure.add(1).cast::<u64>().add(index).write(TAG_UNDEFINED);
        }
    }
    let scope = RuntimeHandleScope::new();
    let call = Activation::root(&scope, closure);
    call.set(STARTED, 0.0);
    call.set(DONE, f64::from_bits(TAG_FALSE));
    call.set(EXECUTING, f64::from_bits(TAG_FALSE));
    call.set(CALLEE, root_get(callee_idx));
    call.set(SCOPE, root_get(ctx.variable_env_idx));
    call.set(BODY_SCOPE, root_get(body_env_idx));
    call.set(THIS, root_get(ctx.this_idx));
    call.set(POSITION, NOT_STARTED);
    let owner = || crate::value::js_nanbox_get_pointer(root_get(callee_idx)) as *const _;
    match kind {
        Suspends::Async => {
            call.new_promise();
            let promise = scope.root_nanbox_f64(bridge::attach_intrinsic_prototype(
                call.get(PROMISE),
                root_get(ctx.intrinsics_idx),
                "Promise",
            ));
            drive_async(&call, Resume::Next, bridge::undefined());
            promise.get_nanbox_f64()
        }
        Suspends::Generator => crate::object::js_generator_create(call.0.get_nanbox_f64(), owner()),
        Suspends::AsyncGenerator => {
            crate::feature_hooks::js_runtime_install_promise_api();
            crate::object::js_async_generator_create(call.0.get_nanbox_f64(), owner())
        }
    }
}

/// What a caller gets of a call that threw before it started: an async
/// function rejects.
pub(super) fn rejected(error: f64) -> f64 {
    let scope = RuntimeHandleScope::new();
    let error = scope.root_nanbox_f64(error);
    let promise = scope.root_raw_mut_ptr(crate::promise::js_promise_new());
    promise.with_mut_ptr(|promise| {
        crate::promise::js_promise_reject(promise, error.get_nanbox_f64());
    });
    promise.with_mut_ptr::<crate::promise::Promise, _>(|promise| {
        crate::value::js_nanbox_pointer(promise as i64)
    })
}

/// No program reaches an async function's activation.
extern "C" fn async_private_body(
    _closure: *const ClosureHeader,
    _this: JsThis,
    _value: f64,
) -> f64 {
    bridge::undefined()
}

// ── entries ────────────────────────────────────────────────────────────────

#[cfg(not(panic = "abort"))]
extern "C-unwind" fn generator_step(
    closure: *const ClosureHeader,
    _this: JsThis,
    op: f64,
    arg: f64,
) -> f64 {
    generator_step_impl(closure, op, arg)
}

#[cfg(panic = "abort")]
extern "C" fn generator_step(
    closure: *const ClosureHeader,
    _this: JsThis,
    op: f64,
    arg: f64,
) -> f64 {
    generator_step_impl(closure, op, arg)
}

/// The resume body of a generator record: `next`, `return` and `throw` are 0,
/// 1 and 2. The value is returned raw, its kind goes to the record.
fn generator_step_impl(closure: *const ClosureHeader, op: f64, arg: f64) -> f64 {
    let scope = RuntimeHandleScope::new();
    let call = Activation::root(&scope, closure);
    let how = match op {
        1.0 => Resume::Return,
        2.0 => Resume::Throw,
        _ => Resume::Next,
    };
    call.set(STARTED, 1.0);
    let (value, kind) = match crate::exception::catch_thrown(|| run_activation(&call, how, arg)) {
        Ok(Outcome::Yield(value, kind)) => (value, kind),
        Ok(Outcome::Return(value)) => {
            let value = scope.root_nanbox_f64(value);
            call.set(DONE, f64::from_bits(TAG_TRUE));
            (value.get_nanbox_f64(), STEP_DONE)
        }
        Ok(Outcome::Await(_)) => unreachable!("a generator has no await"),
        Err(error) => {
            let error = error.root(&scope);
            call.set(DONE, f64::from_bits(TAG_TRUE));
            call.set(EXECUTING, f64::from_bits(TAG_FALSE));
            crate::exception::rethrow_caught(error.caught())
        }
    };
    let value = scope.root_nanbox_f64(value);
    call.set(STEP_KIND, f64::from(kind));
    value.get_nanbox_f64()
}

/// The step body of an async generator record: the promise of one request.
/// `op` is false for `next`, true for `throw`, else 2.
extern "C" fn async_generator_step(
    closure: *const ClosureHeader,
    _this: JsThis,
    arg: f64,
    op: f64,
) -> f64 {
    let scope = RuntimeHandleScope::new();
    let call = Activation::root(&scope, closure);
    let arg = scope.root_nanbox_f64(arg);
    let how = match op.to_bits() {
        TAG_FALSE => Resume::Next,
        TAG_TRUE => Resume::Throw,
        _ => Resume::Return,
    };
    call.new_promise();
    let promise = scope.root_nanbox_f64(call.get(PROMISE));
    let position = call.position();
    if position == FINISHED || (position == NOT_STARTED && how != Resume::Next) {
        call.finish();
        match how {
            Resume::Next => settle(&call, Outcome::Return(bridge::undefined()), true),
            Resume::Return => settle(&call, Outcome::Return(arg.get_nanbox_f64()), true),
            Resume::Throw => {
                crate::promise::js_promise_reject(call.promise(), arg.get_nanbox_f64());
            }
        }
    } else {
        drive_async(&call, how, arg.get_nanbox_f64());
    }
    promise.get_nanbox_f64()
}

extern "C" fn on_fulfilled(closure: *const ClosureHeader, _this: JsThis, value: f64) -> f64 {
    resume_from_reaction(closure, Resume::Next, value)
}

extern "C" fn on_rejected(closure: *const ClosureHeader, _this: JsThis, value: f64) -> f64 {
    resume_from_reaction(closure, Resume::Throw, value)
}

fn resume_from_reaction(closure: *const ClosureHeader, how: Resume, value: f64) -> f64 {
    let scope = RuntimeHandleScope::new();
    let call = f64::from_bits(crate::closure::js_closure_get_capture_bits(closure, 0));
    let call = Activation(scope.root_nanbox_f64(call));
    drive_async(&call, how, value);
    bridge::undefined()
}

// ── promises ───────────────────────────────────────────────────────────────

/// Run the call until it awaits something pending or settles its promise.
fn drive_async(call: &Activation<'_>, how: Resume, value: f64) {
    let scope = RuntimeHandleScope::new();
    let value = scope.root_nanbox_f64(value);
    let mut how = how;
    loop {
        let sent = value.get_nanbox_f64();
        let outcome = crate::exception::catch_thrown(|| run_activation(call, how, sent));
        let awaited = match outcome {
            Ok(Outcome::Await(awaited)) => awaited,
            Ok(outcome) => return settle(call, outcome, is_generator(call)),
            Err(error) => {
                let error = error.root(&scope);
                crate::promise::js_promise_reject(call.promise(), error.value());
                return;
            }
        };
        match crate::promise::js_promise_resolved_catching(awaited) {
            Ok(promise) => return attach(call, promise),
            // Reading `constructor` or `then` threw: that is the await's throw.
            Err(error) => {
                value.set_nanbox_f64(error);
                how = Resume::Throw;
            }
        }
    }
}

fn is_generator(call: &Activation<'_>) -> bool {
    let function = super::lookup_fn(Captures::of(call.get(CALLEE)).fn_id);
    function.is_some_and(|function| {
        matches!(&function.body, InterpBody::Steps(program) if program.kind != Suspends::Async)
    })
}

fn settle(call: &Activation<'_>, outcome: Outcome, is_generator: bool) {
    let (value, done) = match outcome {
        Outcome::Return(value) => (value, true),
        Outcome::Yield(value, _) => (value, false),
        Outcome::Await(_) => unreachable!("an await does not settle the call"),
    };
    if is_generator {
        let result = crate::object::js_generator_result(value, i32::from(done));
        crate::promise::js_promise_resolve(call.promise(), result);
        return;
    }
    let scope = RuntimeHandleScope::new();
    let resolved = crate::exception::catch_thrown(|| {
        crate::promise::resolve_with_adoption(call.promise(), value);
    });
    if let Err(error) = resolved {
        let error = error.root(&scope);
        crate::promise::js_promise_reject(call.promise(), error.value());
    }
}

fn attach(call: &Activation<'_>, promise: *mut crate::promise::Promise) {
    let scope = RuntimeHandleScope::new();
    let promise = scope.root_raw_mut_ptr(promise);
    for (index, info) in [
        (ON_FULFILLED, crate::fn_info!(on_fulfilled, 1)),
        (ON_REJECTED, crate::fn_info!(on_rejected, 1)),
    ] {
        if bridge::is_undefined(call.get(index)) {
            let reaction = crate::closure::js_closure_alloc(info, 1);
            crate::closure::js_closure_set_capture_bits(
                reaction,
                0,
                call.0.get_nanbox_f64().to_bits(),
            );
            // SAFETY: a live closure with one capture, just written.
            unsafe { crate::closure::rebuild_closure_layout_and_barriers(reaction, 1) };
            call.set(index, crate::value::js_nanbox_pointer(reaction as i64));
        }
    }
    let reaction = |index| crate::value::js_nanbox_get_pointer(call.get(index)) as *const _;
    promise.with_mut_ptr(|promise| {
        crate::promise::js_promise_attach_handlers(
            promise,
            reaction(ON_FULFILLED),
            reaction(ON_REJECTED),
        );
    });
}

// ── running ────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Resume {
    Next,
    Throw,
    Return,
}

/// Where a run of the call ended other than by a throw.
enum Outcome {
    Await(f64),
    /// The value and its kind in a generator record.
    Yield(f64, u32),
    Return(f64),
}

/// Go on from the position until the next suspension or the end. Throws what
/// the call does not catch.
fn run_activation(call: &Activation<'_>, how: Resume, value: f64) -> Outcome {
    super::interp_entry(|| run_entered(call, how, value))
}

fn run_entered(call: &Activation<'_>, how: Resume, value: f64) -> Outcome {
    let base = roots_len();
    let value_idx = root_push(value);
    let captures = Captures::of(call.get(CALLEE));
    let function = super::function_owner::pin_function(captures.fn_id)
        .expect("an activation owns its function's cell");
    let InterpBody::Steps(program) = &function.body else {
        unreachable!("only a function that suspends has an activation");
    };
    // The call that starts an async function is counted until it returns.
    let counted = program.kind != Suspends::Async || call.position() != NOT_STARTED;
    if counted && call_depth_enter().is_err() {
        bridge::throw_range_error("Maximum call stack size exceeded (interpreted)");
    }
    let scope_idx = root_push(call.get(SCOPE));
    let body_idx = root_push(call.get(BODY_SCOPE));
    let mentions = &function.prologue.mentions;
    let frame = Frame {
        program,
        ctx: Ctx {
            this_idx: root_push(call.get(THIS)),
            ret_idx: root_push(bridge::undefined()),
            global_idx: root_push(captures.global),
            intrinsics_idx: root_push(captures.intrinsics),
            variable_env_idx: scope_idx,
            strict: function.strict,
            strings_allowed: captures.strings_allowed,
            wasm_allowed: captures.wasm_allowed,
            owner_fn: captures.fn_id,
            may_eval: mentions.eval,
            makes_closures: mentions.closures || mentions.eval,
        },
        body_idx,
        env_idx: root_push(root_get(body_idx)),
        depth: Cell::new(0),
        position: Cell::new(0),
    };
    let saved = super::interp_savepoint();
    let mut unhandled = frame.enter(call.position(), how, value_idx);
    let outcome = loop {
        if !unhandled {
            match crate::exception::catch_thrown(|| frame.steps()) {
                Ok(outcome) => break outcome,
                Err(error) => {
                    super::interp_restore(saved);
                    root_set(value_idx, error.value());
                }
            }
        }
        unhandled = false;
        // The value at `value_idx` is thrown at the current step.
        let step = program.steps.get(frame.position.get());
        let Some(handler) = step.and_then(|step| step.handler) else {
            call.finish();
            crate::exception::throw_program_value(root_get(value_idx))
        };
        let handler = program.handlers[handler as usize];
        frame.write(handler.value, root_get(value_idx));
        frame.go(handler.target);
        // The scope of the handler, not of what threw.
        frame.depth.set(u32::MAX);
    };
    let outcome = match outcome {
        Outcome::Return(value) => {
            root_set(value_idx, value);
            call.finish();
            Outcome::Return(root_get(value_idx))
        }
        suspended => {
            call.set(POSITION, frame.position.get() as f64);
            suspended
        }
    };
    roots_truncate(base);
    if counted {
        call_depth_leave();
    }
    outcome
}

/// Whether a method that was read before the arguments ran is called as that
/// value. A built-in one of a primitive or a native object is called by its
/// name: not every such receiver has it as a value.
fn calls_as_value(callee: f64, this: f64) -> bool {
    (bridge::is_ordinary_object(this) && !resolves_callee_first(this))
        || (crate::object::value_is_callable(callee)
            && !crate::builtin_write_guard::is_builtin_function(callee))
}

struct Frame<'p> {
    program: &'p Program,
    ctx: Ctx,
    /// Root of the scope of the body, that of depth 0.
    body_idx: usize,
    /// Root of the innermost open scope, that of `depth`.
    env_idx: usize,
    depth: Cell<u32>,
    position: Cell<usize>,
}

impl Frame<'_> {
    fn scope(&self) -> f64 {
        root_get(self.ctx.variable_env_idx)
    }

    fn read(&self, slot: Slot) -> f64 {
        let name = &self.program.slots[slot.0 as usize];
        env::own(self.scope(), name).unwrap_or_else(bridge::undefined)
    }

    fn write(&self, slot: Slot, value: f64) {
        env::define(self.scope(), &self.program.slots[slot.0 as usize], value);
    }

    fn go(&self, label: Label) {
        self.position.set(self.program.position(label));
    }

    fn eval(&self, expr: &ast::Expr) -> f64 {
        eval_expr(&self.ctx, expr, self.env_idx)
    }

    /// Set the position to go on from; true when the value is thrown there.
    fn enter(&self, position: f64, how: Resume, value_idx: usize) -> bool {
        if position == NOT_STARTED {
            return false;
        }
        let at = position as usize;
        self.position.set(at);
        self.depth.set(u32::MAX);
        let value = root_get(value_idx);
        match (&self.program.steps[at].op, how) {
            (Op::Await { out, .. } | Op::Yield { out, .. }, Resume::Next) => {
                self.write(*out, value);
                self.position.set(at + 1);
                false
            }
            (Op::Yield { out, on_return, .. }, Resume::Return) => {
                self.write(*out, value);
                self.go(*on_return);
                false
            }
            (
                Op::Yield {
                    out,
                    on_throw: Some(on_throw),
                    ..
                },
                Resume::Throw,
            ) => {
                self.write(*out, value);
                self.go(*on_throw);
                false
            }
            _ => true,
        }
    }

    /// Root the scope a step at `depth` runs in.
    fn select_scope(&self, depth: u32) {
        if self.depth.replace(depth) == depth {
            return;
        }
        let scope = if depth == 0 {
            root_get(self.body_idx)
        } else {
            env::own(self.scope(), &self.program.scopes[depth as usize])
                .expect("a scope is stored when it is opened")
        };
        root_set(self.env_idx, scope);
    }

    /// Make `scope` the innermost one, at `depth`.
    fn open_scope(&self, scope: f64, depth: u32) {
        root_set(self.env_idx, scope);
        self.depth.set(depth);
        let name = &self.program.scopes[depth as usize];
        env::define(self.scope(), name, root_get(self.env_idx));
    }

    fn steps(&self) -> Outcome {
        loop {
            super::interp_safepoint();
            let Some(step) = self.program.steps.get(self.position.get()) else {
                return Outcome::Return(bridge::undefined());
            };
            self.select_scope(step.depth);
            let base = roots_len();
            if let Some(outcome) = self.step(&step.op, step.depth) {
                roots_truncate(base);
                return outcome;
            }
            roots_truncate(base);
        }
    }

    /// Run one step and set the position of the next one.
    fn step(&self, op: &Op, depth: u32) -> Option<Outcome> {
        let next = self.position.get() + 1;
        // Only what falls through goes on with the next step; a throw belongs
        // to this one.
        match op {
            Op::Exec(stmt, on_return) => {
                let flow = interp::exec_stmt(&self.ctx, stmt, self.env_idx);
                if let (Flow::Return, Some((slot, label))) = (flow, on_return) {
                    self.write(*slot, root_get(self.ctx.ret_idx));
                    self.go(*label);
                    return None;
                }
            }
            Op::Set(slot, expr) => {
                let value = self.eval(expr);
                self.write(*slot, value);
            }
            Op::Key { object, key, out } => {
                let nothing = object
                    .as_ref()
                    .is_some_and(|object| bridge::is_nullish(self.eval(object)));
                let mut value = self.eval(key);
                if !nothing {
                    // SAFETY: a live operand; nothing runs before the call.
                    value = unsafe { crate::object::js_to_property_key(value) };
                }
                self.write(*out, value);
            }
            Op::SetNumber(slot, number) => self.write(*slot, f64::from(*number)),
            Op::Jump(label) => {
                self.go(*label);
                return None;
            }
            Op::JumpIf(expr, test, label) => {
                let value = self.eval(expr);
                let holds = match test {
                    Test::Truthy => bridge::truthy(value),
                    Test::Falsy => !bridge::truthy(value),
                    Test::Nullish => bridge::is_nullish(value),
                    Test::Present => !bridge::is_nullish(value),
                };
                if holds {
                    self.go(*label);
                    return None;
                }
            }
            Op::EndFinally {
                state,
                value,
                jumps,
            } => match self.read(*state) as usize {
                0 => {}
                1 => crate::exception::throw_program_value(self.read(*value)),
                jump => {
                    self.go(jumps[jump - 2]);
                    return None;
                }
            },
            Op::Hoist(functions) => {
                interp::hoist_declarations(&self.ctx, functions, self.env_idx, true);
            }
            Op::Enter(functions, names) => {
                let scope = env::env_new_block(root_get(self.env_idx), &names.borrowed());
                self.open_scope(scope, depth + 1);
                interp::hoist_declarations(&self.ctx, functions, self.env_idx, true);
            }
            Op::EnterWith(object) => {
                let object = self.eval(object);
                let scope = interp::with_scope(object, self.env_idx);
                self.open_scope(scope, depth + 1);
            }
            Op::CopyScope(names) => {
                let scope = env::env_copy(root_get(self.env_idx), &names.borrowed());
                self.open_scope(scope, depth);
            }
            Op::BindCatch(pattern, slot) => {
                let value = self.read(*slot);
                interp::bind_pattern(&self.ctx, pattern, value, self.env_idx, true);
            }
            Op::BindHead(head, slot) => {
                interp::bind_for_head(&self.ctx, head, self.read(*slot), self.env_idx);
            }
            Op::Callee { expr, callee, this } => {
                let (value, receiver) = eval_call_callee(&self.ctx, expr, self.env_idx);
                let receiver_idx = root_push(receiver);
                self.write(*callee, value);
                self.write(*this, root_get(receiver_idx));
            }
            Op::Call {
                callee,
                this,
                args,
                text,
                out,
            } => {
                let (callee, this) = (self.read(*callee), self.read(*this));
                let result = call_value(&self.ctx, text, callee, this, args, self.env_idx);
                self.write(*out, result);
            }
            Op::Method {
                callee,
                object,
                call,
                text,
                out,
            } => {
                let callee = self.read(*callee);
                let callee_idx = root_push(callee);
                let this_idx = root_push(self.eval(object));
                let (callee, this) = (root_get(callee_idx), root_get(this_idx));
                let result = if calls_as_value(callee, this) {
                    call_value(&self.ctx, text, callee, this, &call.args, self.env_idx)
                } else {
                    eval_call(&self.ctx, call, self.env_idx)
                };
                self.write(*out, result);
            }
            Op::ForInOpen {
                object,
                keys,
                index,
            } => {
                let object = self.read(*object);
                let list = if bridge::is_nullish(object) {
                    bridge::array_new()
                } else {
                    bridge::for_in_keys(object)
                };
                self.write(*keys, list);
                self.write(*index, 0.0);
            }
            Op::ForInNext {
                keys,
                index,
                out,
                done,
            } => {
                let at = self.read(*index);
                let list = self.read(*keys);
                if at as u32 >= bridge::array_length(list) {
                    self.go(*done);
                    return None;
                }
                self.write(*out, bridge::array_get(list, at as u32));
                self.write(*index, at + 1.0);
            }
            Op::IterOpen {
                iterable,
                iter,
                next,
                is_async,
            } => {
                let iteration = Iteration::open(self.read(*iterable), *is_async);
                self.write(*iter, iteration.iterator());
                self.write(*next, iteration.next_method());
            }
            Op::IterNext {
                iter,
                next,
                out,
                done,
            } => match self.iteration(*iter, *next).step() {
                Some(value) => self.write(*out, value),
                None => {
                    self.go(*done);
                    return None;
                }
            },
            Op::IterClose { iter, error } => {
                let open = bridge::boolean(false);
                match error {
                    None => {
                        crate::array::js_iterator_close_if_not_done(self.read(*iter), open);
                    }
                    Some(error) => {
                        let (iter, error) = (self.read(*iter), self.read(*error));
                        crate::array::js_iterator_close_on_throw(iter, open, error);
                    }
                }
            }
            Op::AsyncNext { iter, next, out } => {
                let result = bridge::call_function(self.read(*next), self.read(*iter), &[]);
                self.write(*out, result);
            }
            Op::AsyncResult { result, done } => {
                if self.unpack_result(*result, false, true) {
                    self.go(*done);
                    return None;
                }
            }
            Op::AsyncReturn { iter, out, missing } => {
                let method = bridge::get_member(self.read(*iter), "return");
                if bridge::is_nullish(method) {
                    self.go(*missing);
                    return None;
                }
                let result = bridge::call_function(method, self.read(*iter), &[]);
                self.write(*out, result);
            }
            Op::CheckObject(slot) => {
                crate::symbol::js_iterator_result_validate(self.read(*slot));
            }
            Op::Delegate {
                mode,
                iter,
                next,
                sent,
                out,
                kind,
                is_async,
                missing,
            } => {
                let sent = self.read(*sent);
                let inner = self.read(*iter);
                let mut result_kind = STEP_INNER_RESULT;
                let result = match mode {
                    DelegateMode::Next if *is_async => {
                        bridge::call_function(self.read(*next), inner, &[sent])
                    }
                    DelegateMode::Next => {
                        crate::array::js_iterator_delegate_step(inner, self.read(*next), sent)
                    }
                    DelegateMode::Throw => crate::array::js_iterator_delegate_throw(inner, sent),
                    DelegateMode::Return => {
                        let result = crate::array::js_iterator_delegate_return(inner, sent);
                        if bridge::is_undefined(result) {
                            self.go(*missing);
                            return None;
                        }
                        result
                    }
                };
                let result_idx = root_push(result);
                if *mode == DelegateMode::Next && !*is_async {
                    let (inner, next) = (self.read(*iter), self.read(*next));
                    result_kind = crate::array::js_iterator_delegate_kind(inner, next) as u32;
                }
                self.write(*out, root_get(result_idx));
                self.write(*kind, f64::from(result_kind));
            }
            Op::DelegateResult {
                result,
                kind,
                is_async,
                done,
            } => {
                let finished = match self.read(*kind) as u32 {
                    STEP_YIELD => false,
                    STEP_DONE => true,
                    // An async generator passes the value on, a generator the
                    // very result object.
                    _ if *is_async => self.unpack_result(*result, true, true),
                    _ => self.unpack_result(*result, true, false),
                };
                if finished {
                    self.go(*done);
                    return None;
                }
            }
            Op::Await { value, .. } => return Some(Outcome::Await(self.eval(value))),
            Op::Yield { value, kind, .. } => {
                let value = self.eval(value);
                let kind = kind.map_or(STEP_YIELD, |kind| self.read(kind) as u32);
                return Some(Outcome::Yield(value, kind));
            }
            Op::Throw(slot) => crate::exception::throw_program_value(self.read(*slot)),
            Op::Return(slot) => return Some(Outcome::Return(self.read(*slot))),
        }
        self.position.set(next);
        None
    }

    fn iteration(&self, iter: Slot, next: Slot) -> Iteration {
        Iteration::resume(self.read(iter), self.read(next))
    }

    /// Whether an iterator result is done. Its value takes its place where the
    /// caller wants it: of a done one, of another one.
    fn unpack_result(&self, slot: Slot, of_done: bool, of_open: bool) -> bool {
        crate::symbol::js_iterator_result_validate(self.read(slot));
        let done = bridge::truthy(bridge::get_member(self.read(slot), "done"));
        if if done { of_done } else { of_open } {
            self.write(slot, bridge::get_member(self.read(slot), "value"));
        }
        done
    }
}
