//! Iteration and copying of interpreted code: `for-of`, spread, array and
//! object patterns.
//!
//! An array with the built-in iterator is read by index; every other value
//! goes through its iterator, which is closed when the loop or the pattern ends
//! before the iterator does.

use std::cell::Cell;

use perry_parser::swc_ecma_ast as ast;

use super::bridge;
use super::class::eval_property_key;
use super::interp::{Ctx, bind_pattern};
use super::{root_get, root_push, root_set, roots_truncate};

/// An iterator and its `next`, rooted.
pub(super) struct Iteration {
    iter_idx: usize,
    next_idx: usize,
}

impl Iteration {
    pub(super) fn of(iterable: f64) -> Self {
        Self::open(iterable, false)
    }

    pub(super) fn open(iterable: f64, is_async: bool) -> Self {
        if is_async {
            let iter_idx = root_push(crate::array::js_get_async_iterator(iterable));
            let next = bridge::get_member(root_get(iter_idx), "next");
            return Self::resume(root_get(iter_idx), next);
        }
        let iter_idx = root_push(crate::symbol::js_get_iterator(iterable));
        // SAFETY: a live iterator.
        let next = unsafe { crate::array::js_iterator_next_method(root_get(iter_idx)) };
        let next_idx = root_push(next);
        Self { iter_idx, next_idx }
    }

    /// The iteration these values belong to.
    pub(super) fn resume(iter: f64, next: f64) -> Self {
        Self {
            iter_idx: root_push(iter),
            next_idx: root_push(next),
        }
    }

    pub(super) fn iterator(&self) -> f64 {
        root_get(self.iter_idx)
    }

    pub(super) fn next_method(&self) -> f64 {
        root_get(self.next_idx)
    }

    pub(super) fn step(&self) -> Option<f64> {
        let mut value = bridge::undefined();
        // SAFETY: live values; `value` is this frame's.
        let done = unsafe {
            crate::array::js_iterator_step(
                root_get(self.iter_idx),
                root_get(self.next_idx),
                &mut value,
            )
        };
        (done == 0).then_some(value)
    }

    fn rest(&self) -> f64 {
        // SAFETY: live values.
        unsafe {
            crate::array::js_iterator_step_rest_to_array(
                root_get(self.iter_idx),
                root_get(self.next_idx),
                bridge::boolean(false),
            )
        }
    }

    /// Run `f`, then close the iterator unless it set the cell it was given.
    /// A throw out of `f` wins over one out of the close.
    fn close_on_throw<R>(&self, f: impl FnOnce(&Cell<bool>) -> R) -> R {
        let done = Cell::new(false);
        let saved = super::interp_savepoint();
        match crate::exception::catch_thrown(|| f(&done)) {
            Ok(result) => {
                if !done.get() {
                    crate::array::js_iterator_close_if_not_done(
                        root_get(self.iter_idx),
                        bridge::boolean(false),
                    );
                }
                result
            }
            Err(error) => {
                super::interp_restore(saved);
                let scope = crate::gc::RuntimeHandleScope::new();
                let error = error.root(&scope);
                if !done.get() {
                    crate::array::js_iterator_close_on_throw(
                        root_get(self.iter_idx),
                        bridge::boolean(false),
                        error.value(),
                    );
                }
                crate::exception::rethrow_caught(error.caught())
            }
        }
    }
}

fn iterates_by_index(value: f64) -> bool {
    bridge::is_array_value(value) && crate::array::array_iterates_by_index(value)
}

/// Call `body` with each value of `iterable` until it returns a result.
pub(super) fn for_each<R>(iterable: f64, mut body: impl FnMut(f64) -> Option<R>) -> Option<R> {
    let base = root_push(iterable);
    let result = if iterates_by_index(iterable) {
        let mut index = 0;
        loop {
            // The body can change the length.
            if index >= bridge::array_length(root_get(base)) {
                break None;
            }
            let result = body(bridge::array_get(root_get(base), index));
            if result.is_some() {
                break result;
            }
            index += 1;
        }
    } else {
        let iteration = Iteration::of(root_get(base));
        iteration.close_on_throw(|done| {
            loop {
                // A throw of the iterator itself does not close it.
                done.set(true);
                let value = iteration.step()?;
                done.set(false);
                let result = body(value);
                if result.is_some() {
                    return result;
                }
            }
        })
    };
    roots_truncate(base);
    result
}

/// `[a, , b = 1, ...rest] = value`.
pub(super) fn bind_array_pattern(
    ctx: &Ctx,
    pattern: &ast::ArrayPat,
    value: f64,
    env_idx: usize,
    declare: bool,
) {
    let base = root_push(value);
    if iterates_by_index(value) {
        for (index, element) in pattern.elems.iter().enumerate() {
            let index = index as u32;
            let Some(element) = element else { continue };
            if let ast::Pat::Rest(rest) = element {
                let rest_idx = root_push(bridge::array_new());
                for index in index..bridge::array_length(root_get(base)) {
                    bridge::array_push_rooted(rest_idx, bridge::array_get(root_get(base), index));
                }
                bind_pattern(ctx, &rest.arg, root_get(rest_idx), env_idx, declare);
                break;
            }
            let value = bridge::get_index(root_get(base), bridge::make_number(f64::from(index)));
            bind_pattern(ctx, element, value, env_idx, declare);
        }
    } else {
        let iteration = Iteration::of(root_get(base));
        iteration.close_on_throw(|done| {
            for element in &pattern.elems {
                if let Some(ast::Pat::Rest(rest)) = element {
                    let values = if done.replace(true) {
                        bridge::array_new()
                    } else {
                        iteration.rest()
                    };
                    bind_pattern(ctx, &rest.arg, values, env_idx, declare);
                    break;
                }
                let value = if done.replace(true) {
                    None
                } else {
                    let value = iteration.step();
                    done.set(value.is_none());
                    value
                };
                if let Some(element) = element {
                    let value = value.unwrap_or_else(bridge::undefined);
                    bind_pattern(ctx, element, value, env_idx, declare);
                }
            }
        });
    }
    roots_truncate(base);
}

/// `{ a, b: c, d = 1, ...rest } = value`.
pub(super) fn bind_object_pattern(
    ctx: &Ctx,
    pattern: &ast::ObjectPat,
    value: f64,
    env_idx: usize,
    declare: bool,
) {
    if bridge::is_nullish(value) {
        bridge::throw_type_error("Cannot destructure a nullish value");
    }
    let base = root_push(value);
    // The names a trailing `...rest` leaves out.
    let has_rest = matches!(pattern.props.last(), Some(ast::ObjectPatProp::Rest(_)));
    let taken_idx = root_push(bridge::undefined());
    if has_rest {
        root_set(taken_idx, bridge::array_new());
    }
    for prop in &pattern.props {
        match prop {
            ast::ObjectPatProp::KeyValue(kv) => {
                let key_idx = root_push(eval_property_key(ctx, &kv.key, env_idx));
                if has_rest {
                    bridge::array_push_rooted(taken_idx, root_get(key_idx));
                }
                let value = bridge::get_index(root_get(base), root_get(key_idx));
                bind_pattern(ctx, &kv.value, value, env_idx, declare);
                roots_truncate(key_idx);
            }
            ast::ObjectPatProp::Assign(assign) => {
                let name: &str = &assign.key.id.sym;
                if has_rest {
                    bridge::array_push_rooted(taken_idx, bridge::make_string(name));
                }
                let mut value = bridge::get_member(root_get(base), name);
                if bridge::is_undefined(value)
                    && let Some(default) = &assign.value
                {
                    value = super::expr::eval_named(ctx, default, env_idx, name);
                }
                let value_idx = root_push(value);
                if declare {
                    super::env::define(root_get(env_idx), name, root_get(value_idx));
                } else {
                    super::env::assign(root_get(env_idx), name, root_get(value_idx), ctx.strict);
                }
                roots_truncate(value_idx);
            }
            ast::ObjectPatProp::Rest(rest) => {
                let taken = crate::value::js_nanbox_get_pointer(root_get(taken_idx));
                let rest_object = crate::object::js_object_rest(
                    root_get(base),
                    taken as *const crate::array::ArrayHeader,
                );
                let rest_object = bridge::attach_intrinsic_prototype(
                    crate::value::js_nanbox_pointer(rest_object as i64),
                    root_get(ctx.intrinsics_idx),
                    "Object",
                );
                bind_pattern(ctx, &rest.arg, rest_object, env_idx, declare);
            }
        }
    }
    roots_truncate(base);
}
