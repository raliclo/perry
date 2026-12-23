//! A classic `for` head's `let` that a closure shares with its iteration.
//!
//! Each iteration has its own copy of the head's bindings, and the copy is
//! made before the update runs (ECMA-262 14.7.4.4). Codegen gives a closure
//! the VALUE a head binding has when the closure is created. That is exact
//! while nothing writes the binding between that point and the end of the
//! iteration, as in `for (let i = 0; i < n; i++) f.push(() => i)`. It loses
//! every other write, also the one of the immediately called arrow that a
//! destructuring assignment lowers to: `[i] = [i + 1]` in an update never
//! ended the loop (#17701).
//!
//! Such a binding becomes a one-element array, `i[0]`, and the update starts
//! by giving it a new array with the old value. The closures of an iteration
//! then copy the array of that iteration, and share its element.

use std::collections::HashSet;

use super::shared_mutable_capture::{rewrite_expr, rewrite_stmts};
use super::*;
use crate::ir::*;
use crate::types::LocalId;
use crate::walker::walk_expr_children_mut;

/// `prelude` holds what the head's declarators lowered to ahead of the loop.
pub(crate) fn share_loop_head(
    ctx: &mut LoweringContext,
    prelude: &mut [Stmt],
    init: &mut Option<Box<Stmt>>,
    condition: &mut Option<Expr>,
    update: &mut Option<Expr>,
    body: &mut [Stmt],
) {
    let hoisted: Vec<LocalId> = prelude
        .iter()
        .filter_map(|s| match s {
            Stmt::Let { id, .. } if ctx.classic_for_lexical_bindings.contains(id) => Some(*id),
            _ => None,
        })
        .collect();
    let slot = match init.as_deref() {
        Some(Stmt::Let { id, .. }) => Some(*id),
        _ => None,
    };
    if hoisted.is_empty() && slot.is_none() {
        return;
    }

    // The update works on the next iteration's copy, so its captures and its
    // writes are counted apart from those of the test and the body.
    let mut kept = Region::default();
    condition.iter().for_each(|e| kept.expr(e));
    body.iter().for_each(|s| kept.stmt(s));
    let mut next = Region::default();
    update.iter().for_each(|e| next.expr(e));
    let shared = |id: &LocalId| kept.shares(id) || next.shares(id);
    let hoisted: Vec<LocalId> = hoisted.into_iter().filter(shared).collect();
    let cells: HashSet<LocalId> = hoisted.iter().copied().chain(slot.filter(shared)).collect();
    if cells.is_empty() {
        return;
    }

    let mut head_captures = HashSet::new();
    for stmt in prelude.iter() {
        collect_closure_captures_stmt(stmt, &mut head_captures);
    }
    rewrite_stmts(prelude, &cells, &cells);
    if let Some(stmt) = init {
        rewrite_stmts(std::slice::from_mut(stmt.as_mut()), &cells, &cells);
    }
    for expr in condition.iter_mut().chain(update.iter_mut()) {
        rewrite_expr(expr, &cells, &cells);
        drop_cell_writes(expr, &cells);
    }
    rewrite_stmts(body, &cells, &cells);
    for stmt in body.iter_mut() {
        for_each_expr_mut(stmt, &mut |e| drop_cell_writes(e, &cells));
    }

    // A closure of the head itself has the head's binding, which no iteration
    // writes: the first iteration starts with a copy too.
    if init.is_none() && hoisted.iter().any(|id| head_captures.contains(id)) {
        *init = Some(Box::new(Stmt::Expr(sequence(
            hoisted.iter().map(|id| copied_cell(*id)).collect(),
        ))));
    }
    let mut steps: Vec<Expr> = hoisted.iter().map(|id| copied_cell(*id)).collect();
    steps.extend(slot.filter(|id| cells.contains(id)).map(copied_cell));
    steps.extend(update.take());
    *update = Some(sequence(steps));
    ctx.loop_head_cells.extend(cells);
}

fn sequence(mut steps: Vec<Expr>) -> Expr {
    if steps.len() == 1 {
        steps.remove(0)
    } else {
        Expr::Sequence(steps)
    }
}

/// `id = [id[0]]`
fn copied_cell(id: LocalId) -> Expr {
    let value = Expr::IndexGet {
        object: Box::new(Expr::LocalGet(id)),
        index: Box::new(Expr::Integer(0)),
        byte_offset: 0,
        byte_end: 0,
        element_offset: 0,
    };
    Expr::LocalSet(id, Box::new(Expr::Array(vec![value], None)))
}

/// What one part of the loop does with the locals it does not declare.
#[derive(Default)]
struct Region {
    captured: HashSet<LocalId>,
    written_by_closure: HashSet<LocalId>,
    written: HashSet<LocalId>,
}

impl Region {
    fn stmt(&mut self, stmt: &Stmt) {
        collect_closure_captures_stmt(stmt, &mut self.captured);
        collect_closure_assigned_stmt(stmt, &mut self.written_by_closure);
        collect_scope_level_assigns_stmt(stmt, &mut self.written);
    }

    fn expr(&mut self, expr: &Expr) {
        collect_closure_captures_expr(expr, &mut self.captured);
        collect_closure_assigned_expr(expr, &mut self.written_by_closure);
        collect_scope_level_assigns_expr(expr, &mut self.written);
    }

    /// A closure writes the binding, or a write can follow a capture.
    fn shares(&self, id: &LocalId) -> bool {
        self.written_by_closure.contains(id)
            || self.captured.contains(id) && self.written.contains(id)
    }
}

/// A closure writes the element of a cell, never the binding: the generator
/// transform copies a capture that nobody writes once per iteration.
fn drop_cell_writes(expr: &mut Expr, cells: &HashSet<LocalId>) {
    if let Expr::Closure {
        body,
        mutable_captures,
        ..
    } = expr
    {
        mutable_captures.retain(|id| !cells.contains(id));
        for stmt in body {
            for_each_expr_mut(stmt, &mut |e| drop_cell_writes(e, cells));
        }
    }
    walk_expr_children_mut(expr, &mut |e| drop_cell_writes(e, cells));
}

fn for_each_expr_mut(stmt: &mut Stmt, f: &mut dyn FnMut(&mut Expr)) {
    let all = |stmts: &mut Vec<Stmt>, f: &mut dyn FnMut(&mut Expr)| {
        stmts.iter_mut().for_each(|s| for_each_expr_mut(s, f));
    };
    match stmt {
        Stmt::Let { init, .. } => init.iter_mut().for_each(f),
        Stmt::Expr(e) | Stmt::Throw(e) => f(e),
        Stmt::Return(e, _) => e.iter_mut().for_each(f),
        Stmt::If {
            condition,
            then_branch,
            else_branch,
        } => {
            f(condition);
            all(then_branch, f);
            else_branch.iter_mut().for_each(|b| all(b, f));
        }
        Stmt::While { condition, body } | Stmt::DoWhile { body, condition } => {
            f(condition);
            all(body, f);
        }
        Stmt::For {
            init,
            condition,
            update,
            body,
        } => {
            init.iter_mut().for_each(|s| for_each_expr_mut(s, f));
            condition.iter_mut().chain(update).for_each(&mut *f);
            all(body, f);
        }
        Stmt::Labeled { body, .. } => for_each_expr_mut(body, f),
        Stmt::Try {
            body,
            catch,
            finally,
            ..
        } => {
            all(body, f);
            catch.iter_mut().for_each(|c| all(&mut c.body, f));
            finally.iter_mut().for_each(|b| all(b, f));
        }
        Stmt::Switch {
            discriminant,
            cases,
            ..
        } => {
            f(discriminant);
            for case in cases {
                case.test.iter_mut().for_each(&mut *f);
                all(&mut case.body, f);
            }
        }
        _ => {}
    }
}
