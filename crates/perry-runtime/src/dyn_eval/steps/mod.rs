//! The body of an async function or a generator as a list of steps.
//!
//! The tree-walker cannot stop in the middle of an expression, so the text of
//! such a body is rewritten once: whatever an `await` or `yield` interrupts
//! becomes steps of its own, and what it had computed so far goes to slots.
//! Everything between two suspensions stays an ordinary tree that `interp.rs`
//! and `expr.rs` run. A slot is a binding of the call's scope under a name no
//! identifier has, so a suspended call is a position and one scope object
//! (`coroutine.rs`): nothing of it is on the native stack or in Rust memory.

mod expression;
mod statement;

use perry_parser::run_time_text::{LexicalName, lexical_names};
use perry_parser::swc_ecma_ast as ast;
use swc_ecma_visit::{Visit, VisitWith};

pub(super) const INTERNAL_PREFIX: &str = "perry dyn ";

/// What kind of function a body belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Suspends {
    Async,
    Generator,
    AsyncGenerator,
}

impl Suspends {
    pub(super) fn of(is_async: bool, is_generator: bool) -> Option<Self> {
        match (is_async, is_generator) {
            (true, true) => Some(Self::AsyncGenerator),
            (true, false) => Some(Self::Async),
            (false, true) => Some(Self::Generator),
            (false, false) => None,
        }
    }
}

/// The `let`, `const` and `class` names of a scope, and which are `const`.
pub(super) struct Names(Vec<(String, bool)>);

impl Names {
    fn of(names: &[LexicalName<'_>]) -> Self {
        let own = |name: &LexicalName<'_>| (name.name.to_string(), name.constant);
        Names(names.iter().map(own).collect())
    }

    fn of_statements(stmts: &[ast::Stmt]) -> Self {
        let mut names = Vec::new();
        lexical_names(stmts, &mut names);
        Names::of(&names)
    }

    pub(super) fn borrowed(&self) -> Vec<LexicalName<'_>> {
        let names = self.0.iter();
        names
            .map(|(name, constant)| LexicalName {
                name,
                constant: *constant,
            })
            .collect()
    }
}

/// Index into [`Program::slots`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Slot(pub(super) u32);

/// Index into [`Program::labels`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Label(u32);

pub(crate) struct Program {
    pub(super) kind: Suspends,
    pub(super) steps: Vec<Step>,
    pub(super) handlers: Vec<Handler>,
    labels: Vec<u32>,
    /// The names of the slots and of the slots that hold the open scopes.
    pub(super) slots: Vec<String>,
    pub(super) scopes: Vec<String>,
}

impl Program {
    pub(super) fn position(&self, label: Label) -> usize {
        self.labels[label.0 as usize] as usize
    }
}

pub(super) struct Step {
    pub(super) op: Op,
    /// How many scopes are open around the step.
    pub(super) depth: u32,
    /// The innermost [`Program::handlers`] entry around the step.
    pub(super) handler: Option<u32>,
}

/// Where a throw goes, and the slot that takes the thrown value.
#[derive(Clone, Copy)]
pub(super) struct Handler {
    pub(super) target: Label,
    pub(super) value: Slot,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Test {
    Truthy,
    Falsy,
    Nullish,
    Present,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DelegateMode {
    Next,
    Throw,
    Return,
}

pub(super) enum Op {
    /// A statement without a suspension. A `return` in it goes to the label
    /// with its value in the slot; no other jump leaves it.
    Exec(Box<ast::Stmt>, Option<(Slot, Label)>),
    Set(Slot, Box<ast::Expr>),
    SetNumber(Slot, u32),
    /// Convert a key to a property key, unless it is one of this object and the
    /// object is none.
    Key {
        object: Option<Box<ast::Expr>>,
        key: Box<ast::Expr>,
        out: Slot,
    },
    Jump(Label),
    JumpIf(Box<ast::Expr>, Test, Label),
    /// The end of a `finally`: the state slot holds 0 to go on, 1 to throw the
    /// value again, else 2 plus the index of the jump to continue.
    EndFinally {
        state: Slot,
        value: Slot,
        jumps: Vec<Label>,
    },
    /// Declare these functions in the current scope.
    Hoist(Vec<ast::Stmt>),
    /// Open a scope with these functions and names.
    Enter(Vec<ast::Stmt>, Names),
    EnterWith(Box<ast::Expr>),
    /// The next iteration's copy of these bindings.
    CopyScope(Names),
    BindCatch(Box<ast::Pat>, Slot),
    BindHead(Box<ast::ForHead>, Slot),
    /// Read a callee that is no plain member, and the `this` its call gets.
    Callee {
        expr: Box<ast::Expr>,
        callee: Slot,
        this: Slot,
    },
    Call {
        callee: Slot,
        this: Slot,
        args: Vec<ast::ExprOrSpread>,
        /// How an error names the callee.
        text: Box<ast::Expr>,
        out: Slot,
    },
    /// Call a member that was read into the slot before the arguments ran.
    /// The object and a computed key of `call` are slots.
    Method {
        callee: Slot,
        object: Box<ast::Expr>,
        call: Box<ast::CallExpr>,
        text: Box<ast::Expr>,
        out: Slot,
    },
    ForInOpen {
        object: Slot,
        keys: Slot,
        index: Slot,
    },
    ForInNext {
        keys: Slot,
        index: Slot,
        out: Slot,
        done: Label,
    },
    IterOpen {
        iterable: Slot,
        iter: Slot,
        next: Slot,
        is_async: bool,
    },
    IterNext {
        iter: Slot,
        next: Slot,
        out: Slot,
        done: Label,
    },
    /// Close the iterator; with an error, the error wins over one of the close.
    IterClose {
        iter: Slot,
        error: Option<Slot>,
    },
    /// Call `next` of an async iterator; its promise goes to the slot.
    AsyncNext {
        iter: Slot,
        next: Slot,
        out: Slot,
    },
    /// Unpack the awaited result of `next`.
    AsyncResult {
        result: Slot,
        done: Label,
    },
    /// Call `return` of an async iterator, or go to the label without one.
    AsyncReturn {
        iter: Slot,
        out: Slot,
        missing: Label,
    },
    CheckObject(Slot),
    /// One pull of `yield*`: what the inner iterator gave and which kind it is.
    Delegate {
        mode: DelegateMode,
        iter: Slot,
        next: Slot,
        sent: Slot,
        out: Slot,
        kind: Slot,
        is_async: bool,
        /// Where `return` goes when the inner iterator has none.
        missing: Label,
    },
    /// Go to the label with the value of a result that is done.
    DelegateResult {
        result: Slot,
        kind: Slot,
        is_async: bool,
        done: Label,
    },
    Await {
        value: Box<ast::Expr>,
        out: Slot,
    },
    Yield {
        value: Box<ast::Expr>,
        /// The kind of a `yield*` value.
        kind: Option<Slot>,
        out: Slot,
        on_return: Label,
        on_throw: Option<Label>,
    },
    Throw(Slot),
    Return(Slot),
}

/// A jump that leaves statements early.
#[derive(Clone, PartialEq, Eq)]
enum Leave {
    Break(Option<String>),
    Continue(Option<String>),
    /// With the value in the slot.
    Return(Slot),
}

/// What a [`Leave`] passes or ends at.
enum Exit {
    Target {
        labels: Vec<String>,
        /// Whether `break` without a label ends here.
        plain: bool,
        break_to: Label,
        continue_to: Option<Label>,
    },
    Finally {
        state: Slot,
        value: Slot,
        entry: Label,
        outside: Option<u32>,
        jumps: Vec<(Leave, Label)>,
    },
    /// The body of a `for-of`: leaving closes the iterator.
    Close {
        iter: Slot,
        is_async: bool,
        outside: Option<u32>,
    },
}

const UNBOUND: u32 = u32::MAX;

pub(super) struct Builder {
    kind: Suspends,
    steps: Vec<Step>,
    handlers: Vec<Handler>,
    labels: Vec<u32>,
    slots: u32,
    depth: u32,
    max_depth: u32,
    handler: Option<u32>,
    exits: Vec<Exit>,
    unsupported: Option<&'static str>,
}

/// Rewrite a body; the error names what cannot be.
pub(super) fn build(kind: Suspends, body: super::InterpBody) -> Result<Program, &'static str> {
    let mut b = Builder {
        kind,
        steps: Vec::new(),
        handlers: Vec::new(),
        labels: Vec::new(),
        slots: 0,
        depth: 0,
        max_depth: 0,
        handler: None,
        exits: Vec::new(),
        unsupported: None,
    };
    match body {
        super::InterpBody::Block(stmts) => {
            let (functions, stmts) = statement::split_functions(stmts);
            b.push(Op::Hoist(functions));
            b.statements(stmts);
        }
        super::InterpBody::Expr(expr) => {
            let value = b.set(*expr);
            b.return_value(value);
        }
        super::InterpBody::Steps(program) => return Ok(*program),
    }
    if let Some(what) = b.unsupported {
        return Err(what);
    }
    debug_assert!(b.labels.iter().all(|&position| position != UNBOUND));
    Ok(Program {
        kind,
        steps: b.steps,
        handlers: b.handlers,
        labels: b.labels,
        slots: (0..b.slots).map(slot_name).collect(),
        scopes: (0..=b.max_depth)
            .map(|depth| format!("{INTERNAL_PREFIX}scope {depth}"))
            .collect(),
    })
}

fn slot_name(index: u32) -> String {
    format!("{INTERNAL_PREFIX}slot {index}")
}

impl Builder {
    fn push(&mut self, op: Op) {
        self.steps.push(Step {
            op,
            depth: self.depth,
            handler: self.handler,
        });
    }

    fn slot(&mut self) -> Slot {
        self.slots += 1;
        Slot(self.slots - 1)
    }

    fn label(&mut self) -> Label {
        self.labels.push(UNBOUND);
        Label(self.labels.len() as u32 - 1)
    }

    fn bind(&mut self, label: Label) {
        self.labels[label.0 as usize] = self.steps.len() as u32;
    }

    fn bound_label(&mut self) -> Label {
        let label = self.label();
        self.bind(label);
        label
    }

    /// The step after this opens one more scope.
    fn enter(&mut self, op: Op) {
        self.push(op);
        self.depth += 1;
        self.max_depth = self.max_depth.max(self.depth);
    }

    fn handle(&mut self, target: Label, value: Slot) {
        self.handlers.push(Handler { target, value });
        self.handler = Some(self.handlers.len() as u32 - 1);
    }

    fn unsupported(&mut self, what: &'static str) {
        self.unsupported.get_or_insert(what);
    }

    /// Await a slot in place.
    fn await_slot(&mut self, slot: Slot) {
        self.push(Op::Await {
            value: read(slot),
            out: slot,
        });
    }

    /// `return` with this value.
    fn return_value(&mut self, value: Slot) {
        if self.kind == Suspends::AsyncGenerator {
            self.await_slot(value);
        }
        self.leave(Leave::Return(value));
    }

    /// Jump out of the statements around, through their `finally`s and closes.
    fn leave(&mut self, leave: Leave) {
        let handler = self.handler;
        for index in (0..self.exits.len()).rev() {
            match &self.exits[index] {
                Exit::Target {
                    labels,
                    plain,
                    break_to,
                    continue_to,
                } => {
                    let named =
                        |name: &Option<String>| name.as_ref().map(|name| labels.contains(name));
                    let target = match &leave {
                        Leave::Break(name) if named(name).unwrap_or(*plain) => Some(*break_to),
                        Leave::Continue(name) if named(name).unwrap_or(true) => *continue_to,
                        _ => None,
                    };
                    if let Some(target) = target {
                        self.push(Op::Jump(target));
                        self.handler = handler;
                        return;
                    }
                }
                Exit::Finally {
                    state,
                    value,
                    entry,
                    outside,
                    jumps,
                } => {
                    let (state, value, entry, outside) = (*state, *value, *entry, *outside);
                    // The value travels in the slot of the `finally`.
                    let onward = match &leave {
                        Leave::Return(_) => Leave::Return(value),
                        other => other.clone(),
                    };
                    let known = jumps.iter().position(|(jump, _)| *jump == onward);
                    let number = known.unwrap_or(jumps.len());
                    if known.is_none() {
                        let label = self.label();
                        if let Exit::Finally { jumps, .. } = &mut self.exits[index] {
                            jumps.push((onward, label));
                        }
                    }
                    self.handler = outside;
                    if let Leave::Return(from) = leave {
                        self.push(Op::Set(value, read(from)));
                    }
                    self.push(Op::SetNumber(state, number as u32 + 2));
                    self.push(Op::Jump(entry));
                    self.handler = handler;
                    return;
                }
                Exit::Close {
                    iter,
                    is_async,
                    outside,
                } => {
                    let (iter, is_async) = (*iter, *is_async);
                    self.handler = *outside;
                    self.close_iterator(iter, is_async);
                }
            }
        }
        if let Leave::Return(value) = leave {
            self.push(Op::Return(value));
        }
        self.handler = handler;
    }

    fn close_iterator(&mut self, iter: Slot, is_async: bool) {
        if !is_async {
            self.push(Op::IterClose { iter, error: None });
            return;
        }
        let out = self.slot();
        let missing = self.label();
        self.push(Op::AsyncReturn { iter, out, missing });
        self.await_slot(out);
        self.push(Op::CheckObject(out));
        self.bind(missing);
    }
}

/// The expression that reads a slot.
fn read(slot: Slot) -> Box<ast::Expr> {
    let name = slot_name(slot.0);
    Box::new(ast::Expr::Ident(ast::Ident::from(name.as_str())))
}

fn is_slot(expr: &ast::Expr) -> bool {
    matches!(expr, ast::Expr::Ident(name) if name.sym.starts_with(INTERNAL_PREFIX))
}

/// Whether running `node` can suspend the function it belongs to.
fn suspends(node: &impl VisitWith<SuspendScan>) -> bool {
    let mut scan = SuspendScan(false);
    node.visit_with(&mut scan);
    scan.0
}

struct SuspendScan(bool);

impl Visit for SuspendScan {
    fn visit_expr(&mut self, expr: &ast::Expr) {
        if !self.0 {
            expr.visit_children_with(self);
        }
    }

    fn visit_await_expr(&mut self, _: &ast::AwaitExpr) {
        self.0 = true;
    }

    fn visit_yield_expr(&mut self, _: &ast::YieldExpr) {
        self.0 = true;
    }

    fn visit_for_of_stmt(&mut self, stmt: &ast::ForOfStmt) {
        self.0 |= stmt.is_await;
        stmt.visit_children_with(self);
    }

    // These are functions of their own; a class evaluates its keys here.
    fn visit_function(&mut self, _: &ast::Function) {}
    fn visit_arrow_expr(&mut self, _: &ast::ArrowExpr) {}
    fn visit_constructor(&mut self, _: &ast::Constructor) {}
    fn visit_static_block(&mut self, _: &ast::StaticBlock) {}
}
