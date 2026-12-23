//! `map`, `filter`, `flatMap`, `take` and `drop` over a live Readable: an
//! async iterator that pulls the source one chunk at a time, applies the
//! operator, and becomes the source of the Readable the operator returns.
//! Nothing here waits in place; each step continues from a promise reaction.
use super::*;
use crate::iter_result::iterator_result;

const SHAPE_ID: u32 = 0x7FFF_FF50;
const SOURCE_KEY: &[u8] = b"__perryLiveOperatorSource";
const CALLBACK_KEY: &[u8] = b"__perryLiveOperatorCallback";
const KIND_KEY: &[u8] = b"__perryLiveOperatorKind";
const COUNT_KEY: &[u8] = b"__perryLiveOperatorCount";
/// The iterator of the value `flatMap`'s callback returned last.
const INNER_KEY: &[u8] = b"__perryLiveOperatorInner";
const DONE_KEY: &[u8] = b"__perryLiveOperatorDone";
/// The promise of the last `next()` or `return()`. As in an async generator,
/// the one after it starts when it has settled.
const LAST_KEY: &[u8] = b"__perryLiveOperatorLast";

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Operator {
    Map,
    Filter,
    FlatMap,
    Take,
    Drop,
}

const OPERATORS: [Operator; 5] = [
    Operator::Map,
    Operator::Filter,
    Operator::FlatMap,
    Operator::Take,
    Operator::Drop,
];

/// The Readable `operator` makes of `this`; `None` when `this` has all its
/// chunks already. `argument` is the callback, or the count of `take`/`drop`.
pub(super) fn live_operator(
    this: f64,
    operator: Operator,
    argument: f64,
    opts: f64,
) -> Option<f64> {
    if !async_iterator::is_live_readable(this) {
        return None;
    }
    let scope = crate::gc::RuntimeHandleScope::new();
    let this = scope.root_nanbox_f64(this);
    let argument = scope.root_nanbox_f64(argument);
    let opts = scope.root_nanbox_f64(opts);
    let source = async_iterator::live_readable_iterator(this.get_nanbox_f64())?;
    let source = scope.root_nanbox_f64(source);
    let methods = [
        ("next", crate::fn_info!(operator_next, 0; with_declared(0))),
        (
            "return",
            crate::fn_info!(operator_return, 0; with_declared(0)),
        ),
    ];
    let iterator = build_object(&methods, SHAPE_ID + methods.len() as u32);
    let iterator = scope.root_nanbox_f64(box_pointer(iterator as *const u8));
    let kind = OPERATORS.iter().position(|kind| *kind == operator);
    set_hidden_value(
        iterator.get_nanbox_f64(),
        crate::runtime_state_key!(SOURCE_KEY),
        source.get_nanbox_f64(),
    );
    set_hidden_value(
        iterator.get_nanbox_f64(),
        crate::runtime_state_key!(KIND_KEY),
        kind.unwrap_or(0) as f64,
    );
    let key = if matches!(operator, Operator::Take | Operator::Drop) {
        crate::runtime_state_key!(COUNT_KEY)
    } else {
        crate::runtime_state_key!(CALLBACK_KEY)
    };
    set_hidden_value(iterator.get_nanbox_f64(), key, argument.get_nanbox_f64());
    let result = scope.root_nanbox_f64(js_node_stream_readable_from(iterator.get_nanbox_f64()));
    propagate_stream_state(
        this.get_nanbox_f64(),
        opts.get_nanbox_f64(),
        result.get_nanbox_f64(),
    );
    Some(result.get_nanbox_f64())
}

fn operator_of(iterator: f64) -> Operator {
    let kind = get_hidden_value(iterator, crate::runtime_state_key!(KIND_KEY)).unwrap_or(0.0);
    OPERATORS[kind as usize]
}

fn inner(iterator: f64) -> Option<f64> {
    get_hidden_value(iterator, crate::runtime_state_key!(INNER_KEY))
        .filter(|inner| inner.to_bits() != TAG_UNDEFINED)
}

fn count(iterator: f64) -> f64 {
    get_hidden_value(iterator, crate::runtime_state_key!(COUNT_KEY)).unwrap_or(0.0)
}

fn count_down(iterator: f64) {
    let left = count(iterator) - 1.0;
    set_hidden_value(iterator, crate::runtime_state_key!(COUNT_KEY), left);
}

fn is_done(iterator: f64) -> bool {
    has_truthy_hidden(iterator, crate::runtime_state_key!(DONE_KEY))
}

fn mark_done(iterator: f64) {
    let done = f64::from_bits(TAG_TRUE);
    set_hidden_value(iterator, crate::runtime_state_key!(DONE_KEY), done);
}

/// Take the object under `key` out of the iterator.
fn take(iterator: f64, key: crate::runtime_state_key::NamedStateKey) -> Option<f64> {
    let object = get_hidden_value(iterator, key)?;
    let scope = crate::gc::RuntimeHandleScope::new();
    let object = scope.root_nanbox_f64(object);
    set_hidden_value(iterator, key, f64::from_bits(TAG_UNDEFINED));
    Some(object.get_nanbox_f64()).filter(|object| object.to_bits() != TAG_UNDEFINED)
}

/// Call `return` of an iterator that has one.
fn call_return(iterator: f64) -> Result<f64, f64> {
    let scope = crate::gc::RuntimeHandleScope::new();
    let iterator = scope.root_nanbox_f64(iterator);
    let key = crate::runtime_state_key!(b"return");
    catch_pipeline_throw(|| {
        if !is_callable_value(key.read_value(iterator.get_nanbox_f64())) {
            return f64::from_bits(TAG_UNDEFINED);
        }
        unsafe { key.call_value(iterator.get_nanbox_f64(), std::ptr::null(), 0) }
    })
}

/// End the operator and tell its source iterator, which destroys the source.
fn close(iterator: f64) {
    let scope = crate::gc::RuntimeHandleScope::new();
    let iterator = scope.root_nanbox_f64(iterator);
    mark_done(iterator.get_nanbox_f64());
    if let Some(source) = take(
        iterator.get_nanbox_f64(),
        crate::runtime_state_key!(SOURCE_KEY),
    ) {
        let _ = call_return(source);
    }
}

fn promise_of(value: f64) -> *mut crate::promise::Promise {
    crate::value::js_nanbox_get_pointer(value) as *mut crate::promise::Promise
}

/// One `next()` or `return()` in progress: the iterator, the promise it returned, and the
/// source chunk an operator's callback is deciding on.
struct Step<'s> {
    iterator: crate::gc::RuntimeHandle<'s>,
    promise: crate::gc::RuntimeHandle<'s>,
    chunk: crate::gc::RuntimeHandle<'s>,
}

impl<'s> Step<'s> {
    fn of(scope: &'s crate::gc::RuntimeHandleScope, closure: *const ClosureHeader) -> Self {
        let root = |slot| scope.root_nanbox_f64(js_closure_get_capture_f64(closure, slot));
        Self {
            iterator: root(0),
            promise: root(1),
            chunk: root(2),
        }
    }

    fn resolve(&self, value: f64, done: bool) {
        let result = iterator_result(value, done);
        crate::promise::js_promise_resolve(promise_of(self.promise.get_nanbox_f64()), result);
    }

    fn finish(&self) {
        mark_done(self.iterator.get_nanbox_f64());
        self.resolve(f64::from_bits(TAG_UNDEFINED), true);
    }

    fn fail(&self, reason: f64) {
        let scope = crate::gc::RuntimeHandleScope::new();
        let reason = scope.root_nanbox_f64(reason);
        close(self.iterator.get_nanbox_f64());
        crate::promise::js_promise_reject(
            promise_of(self.promise.get_nanbox_f64()),
            reason.get_nanbox_f64(),
        );
    }

    /// Continue with `on_value` once `value` has settled.
    fn then(&self, value: f64, on_value: *const crate::closure::JsFunctionInfo) {
        let failed = crate::fn_info!(step_failed, 1; with_declared(1));
        self.settled(value, on_value, failed);
    }

    fn settled(
        &self,
        value: f64,
        on_value: *const crate::closure::JsFunctionInfo,
        on_failure: *const crate::closure::JsFunctionInfo,
    ) {
        let scope = crate::gc::RuntimeHandleScope::new();
        let value = scope.root_nanbox_f64(crate::promise::adapt_foreign_promise_value(value));
        let captures = [&self.iterator, &self.promise, &self.chunk];
        let fulfilled = rooted_closure(&scope, on_value, &captures);
        let rejected = rooted_closure(&scope, on_failure, &captures);
        let promise = if crate::promise::js_value_is_promise(value.get_nanbox_f64()) != 0 {
            promise_of(value.get_nanbox_f64())
        } else {
            crate::promise::js_promise_resolved(value.get_nanbox_f64())
        };
        crate::promise::js_promise_attach_handlers(
            promise,
            crate::value::js_nanbox_get_pointer(fulfilled.get_nanbox_f64()) as *mut ClosureHeader,
            crate::value::js_nanbox_get_pointer(rejected.get_nanbox_f64()) as *mut ClosureHeader,
        );
    }

    fn begin_next(&self) {
        if is_done(self.iterator.get_nanbox_f64()) {
            self.resolve(f64::from_bits(TAG_UNDEFINED), true);
        } else {
            self.pull();
        }
    }

    /// Close `flatMap`'s open inner iterator, then the source.
    fn begin_return(&self) {
        mark_done(self.iterator.get_nanbox_f64());
        let Some(inner) = take(
            self.iterator.get_nanbox_f64(),
            crate::runtime_state_key!(INNER_KEY),
        ) else {
            self.close_and_finish();
            return;
        };
        match call_return(inner) {
            Ok(closed) => self.then(closed, crate::fn_info!(step_closed, 1; with_declared(1))),
            Err(reason) => self.fail(reason),
        }
    }

    fn close_and_finish(&self) {
        close(self.iterator.get_nanbox_f64());
        self.finish();
    }

    /// Ask for the next chunk: of `flatMap`'s open inner iterator, else of the
    /// source.
    fn pull(&self) {
        let iterator = || self.iterator.get_nanbox_f64();
        if operator_of(iterator()) == Operator::Take && count(iterator()) <= 0.0 {
            self.close_and_finish();
            return;
        }
        let from = inner(iterator())
            .or_else(|| get_hidden_value(iterator(), crate::runtime_state_key!(SOURCE_KEY)));
        let Some(from) = from else {
            self.finish();
            return;
        };
        let scope = crate::gc::RuntimeHandleScope::new();
        let from = scope.root_nanbox_f64(from);
        let next = catch_pipeline_throw(|| unsafe {
            crate::runtime_state_key!(b"next").call_value(
                from.get_nanbox_f64(),
                std::ptr::null(),
                0,
            )
        });
        match next {
            Ok(next) => self.then(next, crate::fn_info!(step_pulled, 1; with_declared(1))),
            Err(reason) => self.fail(reason),
        }
    }

    /// Call the operator's callback with the chunk; [`step_called`] goes on.
    fn call(&self) {
        let callback = get_hidden_value(
            self.iterator.get_nanbox_f64(),
            crate::runtime_state_key!(CALLBACK_KEY),
        );
        let scope = crate::gc::RuntimeHandleScope::new();
        let callback = scope.root_nanbox_f64(callback.unwrap_or(f64::from_bits(TAG_UNDEFINED)));
        let args = [self.chunk.get_nanbox_f64()];
        let returned = catch_pipeline_throw(|| unsafe {
            crate::closure::js_native_call_value(
                callback.get_nanbox_f64(),
                crate::closure::plain_call_receiver(),
                args.as_ptr(),
                args.len(),
            )
        });
        match returned {
            Ok(value) => self.then(value, crate::fn_info!(step_called, 1; with_declared(1))),
            Err(reason) => self.fail(reason),
        }
    }
}

/// Queue a step behind the last one: `begin` when nothing is in progress, else
/// `queued` once that has settled. Returns the step's promise.
fn enqueue(iterator: f64, begin: fn(&Step), queued: *const crate::closure::JsFunctionInfo) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    let iterator = scope.root_nanbox_f64(iterator);
    let promise = scope.root_nanbox_f64(box_pointer(crate::promise::js_promise_new() as *const u8));
    let returned = scope.root_nanbox_f64(promise.get_nanbox_f64());
    let step = Step {
        iterator,
        promise,
        chunk: scope.root_nanbox_f64(f64::from_bits(TAG_UNDEFINED)),
    };
    let last = crate::runtime_state_key!(LAST_KEY);
    let before = take(step.iterator.get_nanbox_f64(), last)
        .filter(|before| crate::promise::js_promise_state(promise_of(*before)) == 0);
    let before = before.map(|before| scope.root_nanbox_f64(before));
    set_hidden_value(
        step.iterator.get_nanbox_f64(),
        last,
        returned.get_nanbox_f64(),
    );
    match before {
        Some(before) => step.settled(before.get_nanbox_f64(), queued, queued),
        None => begin(&step),
    }
    returned.get_nanbox_f64()
}

extern "C" fn operator_next(closure: *const ClosureHeader, this: crate::closure::JsThis) -> f64 {
    let queued = crate::fn_info!(step_next, 1; with_declared(1));
    enqueue(this_value(closure, this), |step| step.begin_next(), queued)
}

extern "C" fn operator_return(closure: *const ClosureHeader, this: crate::closure::JsThis) -> f64 {
    let queued = crate::fn_info!(step_return, 1; with_declared(1));
    enqueue(
        this_value(closure, this),
        |step| step.begin_return(),
        queued,
    )
}

extern "C" fn step_next(
    closure: *const ClosureHeader,
    _this: crate::closure::JsThis,
    _before: f64,
) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    Step::of(&scope, closure).begin_next();
    f64::from_bits(TAG_UNDEFINED)
}

extern "C" fn step_return(
    closure: *const ClosureHeader,
    _this: crate::closure::JsThis,
    _before: f64,
) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    Step::of(&scope, closure).begin_return();
    f64::from_bits(TAG_UNDEFINED)
}

/// `flatMap`'s inner iterator has closed.
extern "C" fn step_closed(
    closure: *const ClosureHeader,
    _this: crate::closure::JsThis,
    _result: f64,
) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    Step::of(&scope, closure).close_and_finish();
    f64::from_bits(TAG_UNDEFINED)
}

/// The source, or `flatMap`'s inner iterator, answered `next()`.
extern "C" fn step_pulled(
    closure: *const ClosureHeader,
    _this: crate::closure::JsThis,
    result: f64,
) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    let result = scope.root_nanbox_f64(result);
    let step = Step::of(&scope, closure);
    let undefined = f64::from_bits(TAG_UNDEFINED);
    let (done, value) =
        pipeline_iterator_result(result.get_nanbox_f64()).unwrap_or((true, undefined));
    let value = scope.root_nanbox_f64(value);
    let iterator = || step.iterator.get_nanbox_f64();
    if inner(iterator()).is_some() {
        if done {
            set_hidden_value(iterator(), crate::runtime_state_key!(INNER_KEY), undefined);
            step.pull();
        } else {
            // A sync iterator can hand out a promise.
            let yields = crate::fn_info!(step_yields, 1; with_declared(1));
            step.then(value.get_nanbox_f64(), yields);
        }
        return undefined;
    }
    if done {
        step.finish();
        return undefined;
    }
    step.chunk.set_nanbox_f64(value.get_nanbox_f64());
    match operator_of(iterator()) {
        Operator::Take => {
            count_down(iterator());
            step.resolve(step.chunk.get_nanbox_f64(), false);
        }
        Operator::Drop if count(iterator()) > 0.0 => {
            count_down(iterator());
            step.pull();
        }
        Operator::Drop => step.resolve(step.chunk.get_nanbox_f64(), false),
        Operator::Map | Operator::Filter | Operator::FlatMap => step.call(),
    }
    undefined
}

/// The operator's callback returned `value`.
extern "C" fn step_called(
    closure: *const ClosureHeader,
    _this: crate::closure::JsThis,
    value: f64,
) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    let value = scope.root_nanbox_f64(value);
    let step = Step::of(&scope, closure);
    match operator_of(step.iterator.get_nanbox_f64()) {
        Operator::Filter if crate::value::js_is_truthy(value.get_nanbox_f64()) != 0 => {
            step.resolve(step.chunk.get_nanbox_f64(), false);
        }
        Operator::Filter => step.pull(),
        Operator::FlatMap => {
            // node yields every value of the returned iterable.
            let opened = catch_pipeline_throw(|| {
                crate::array::call_symbol_async_iterator(value.get_nanbox_f64())
                    .unwrap_or_else(|| crate::symbol::js_get_iterator(value.get_nanbox_f64()))
            });
            match opened {
                Ok(opened) => {
                    let iterator = step.iterator.get_nanbox_f64();
                    set_hidden_value(iterator, crate::runtime_state_key!(INNER_KEY), opened);
                    step.pull();
                }
                Err(reason) => step.fail(reason),
            }
        }
        Operator::Map | Operator::Take | Operator::Drop => {
            step.resolve(value.get_nanbox_f64(), false);
        }
    }
    f64::from_bits(TAG_UNDEFINED)
}

extern "C" fn step_yields(
    closure: *const ClosureHeader,
    _this: crate::closure::JsThis,
    value: f64,
) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    let value = scope.root_nanbox_f64(value);
    Step::of(&scope, closure).resolve(value.get_nanbox_f64(), false);
    f64::from_bits(TAG_UNDEFINED)
}

extern "C" fn step_failed(
    closure: *const ClosureHeader,
    _this: crate::closure::JsThis,
    reason: f64,
) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    let reason = scope.root_nanbox_f64(reason);
    Step::of(&scope, closure).fail(reason.get_nanbox_f64());
    f64::from_bits(TAG_UNDEFINED)
}
