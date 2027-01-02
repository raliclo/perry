//! Statements as steps. One without a suspension, and without a jump that
//! leaves it, stays whole.

use perry_parser::run_time_text::{let_names, lexical_names, pattern_names};
use perry_parser::swc_ecma_ast as ast;
use swc_ecma_visit::{Visit, VisitWith};

use super::super::interp;
use super::expression::undefined;
use super::{Builder, Exit, Leave, Names, Op, Slot, Test, read, suspends};

/// The function declarations of a statement list, which run first, and the rest.
pub(super) fn split_functions(stmts: Vec<ast::Stmt>) -> (Vec<ast::Stmt>, Vec<ast::Stmt>) {
    stmts
        .into_iter()
        .partition(|stmt| matches!(stmt, ast::Stmt::Decl(ast::Decl::Fn(_))))
}

/// The names a loop head declares with `let` or `const`.
fn head_names(head: &ast::ForHead) -> Names {
    let mut names = Vec::new();
    if let ast::ForHead::VarDecl(var) = head {
        let_names(var, &mut names);
    }
    Names::of(&names)
}

impl Builder {
    pub(super) fn statements(&mut self, stmts: Vec<ast::Stmt>) {
        for stmt in stmts {
            self.statement(stmt, Vec::new());
        }
    }

    fn exec(&mut self, stmt: ast::Stmt) {
        let returns = scan(&stmt).returns;
        let on_return = returns.then(|| (self.slot(), self.label()));
        self.push(Op::Exec(Box::new(stmt), on_return));
        if let Some((value, label)) = on_return {
            let on = self.label();
            self.push(Op::Jump(on));
            self.bind(label);
            self.return_value(value);
            self.bind(on);
        }
    }

    /// Run an expression for its effect.
    fn effect(&mut self, expr: ast::Expr) {
        let expr = self.expression(expr);
        if !super::is_slot(&expr) {
            self.push(Op::Exec(
                Box::new(ast::Stmt::Expr(ast::ExprStmt {
                    span: Default::default(),
                    expr: Box::new(expr),
                })),
                None,
            ));
        }
    }

    /// `labels` are the names in front of the statement.
    fn statement(&mut self, stmt: ast::Stmt, mut labels: Vec<String>) {
        if !suspends(&stmt) && !scan(&stmt).leaves {
            self.exec(stmt);
            return;
        }
        match stmt {
            ast::Stmt::Expr(s) => self.effect(*s.expr),
            ast::Stmt::Decl(decl) => self.declaration(decl),
            ast::Stmt::Block(block) => self.labelled(labels, |b| b.block(block)),
            ast::Stmt::Return(s) => {
                let value = self.set(s.arg.map_or_else(undefined, |arg| *arg));
                self.return_value(value);
            }
            ast::Stmt::Throw(s) => {
                let value = self.set(*s.arg);
                self.push(Op::Throw(value));
            }
            ast::Stmt::Break(s) => {
                self.leave(Leave::Break(s.label.map(|name| name.sym.to_string())));
            }
            ast::Stmt::Continue(s) => {
                self.leave(Leave::Continue(s.label.map(|name| name.sym.to_string())));
            }
            ast::Stmt::Labeled(s) => {
                labels.push(s.label.sym.to_string());
                self.statement(*s.body, labels);
            }
            ast::Stmt::If(s) => self.labelled(labels, |b| {
                let (alt, end) = (b.label(), b.label());
                let test = b.expression(*s.test);
                b.push(Op::JumpIf(Box::new(test), Test::Falsy, alt));
                b.statement(*s.cons, Vec::new());
                b.push(Op::Jump(end));
                b.bind(alt);
                if let Some(other) = s.alt {
                    b.statement(*other, Vec::new());
                }
                b.bind(end);
            }),
            ast::Stmt::With(s) => self.labelled(labels, |b| {
                let object = b.expression(*s.obj);
                b.enter(Op::EnterWith(Box::new(object)));
                b.statement(*s.body, Vec::new());
                b.depth -= 1;
            }),
            ast::Stmt::Try(s) => self.labelled(labels, |b| b.try_statement(*s)),
            ast::Stmt::Switch(s) => self.switch(s, labels),
            ast::Stmt::While(s) => {
                let top = self.bound_label();
                let end = self.label();
                let test = self.expression(*s.test);
                self.push(Op::JumpIf(Box::new(test), Test::Falsy, end));
                self.loop_body(labels, end, top, *s.body);
                self.push(Op::Jump(top));
                self.bind(end);
            }
            ast::Stmt::DoWhile(s) => {
                let top = self.bound_label();
                let (test_at, end) = (self.label(), self.label());
                self.loop_body(labels, end, test_at, *s.body);
                self.bind(test_at);
                let test = self.expression(*s.test);
                self.push(Op::JumpIf(Box::new(test), Test::Truthy, top));
                self.bind(end);
            }
            ast::Stmt::For(s) => self.for_loop(s, labels),
            ast::Stmt::ForIn(s) => {
                let names = head_names(&s.left);
                let object = self.head_value(*s.right, &names);
                let (keys, index, out) = (self.slot(), self.slot(), self.slot());
                self.push(Op::ForInOpen {
                    object,
                    keys,
                    index,
                });
                let top = self.bound_label();
                let end = self.label();
                self.push(Op::ForInNext {
                    keys,
                    index,
                    out,
                    done: end,
                });
                self.iteration(s.left, names, out);
                self.loop_body(labels, end, top, *s.body);
                self.depth -= 1;
                self.push(Op::Jump(top));
                self.bind(end);
            }
            ast::Stmt::ForOf(s) => self.for_of(s, labels),
            ast::Stmt::Empty(_) | ast::Stmt::Debugger(_) => {}
        }
    }

    /// A statement that only `break` with one of its own names ends early.
    fn labelled(&mut self, labels: Vec<String>, body: impl FnOnce(&mut Self)) {
        if labels.is_empty() {
            return body(self);
        }
        let end = self.label();
        self.exits.push(Exit::Target {
            labels,
            plain: false,
            break_to: end,
            continue_to: None,
        });
        body(self);
        self.exits.pop();
        self.bind(end);
    }

    fn loop_body(
        &mut self,
        labels: Vec<String>,
        break_to: super::Label,
        continue_to: super::Label,
        body: ast::Stmt,
    ) {
        self.exits.push(Exit::Target {
            labels,
            plain: true,
            break_to,
            continue_to: Some(continue_to),
        });
        self.statement(body, Vec::new());
        self.exits.pop();
    }

    fn block(&mut self, block: ast::BlockStmt) {
        if !interp::block_needs_environment(true, &block) {
            return self.statements(block.stmts);
        }
        let names = Names::of_statements(&block.stmts);
        let (functions, stmts) = split_functions(block.stmts);
        self.enter(Op::Enter(functions, names));
        self.statements(stmts);
        self.depth -= 1;
    }

    fn declaration(&mut self, decl: ast::Decl) {
        match decl {
            ast::Decl::Var(var) => {
                let mut var = *var;
                for mut declarator in std::mem::take(&mut var.decls) {
                    if suspends(&declarator.name) {
                        self.unsupported("await or yield in a destructuring pattern");
                    }
                    declarator.init = declarator.init.map(|init| Box::new(self.expression(*init)));
                    self.exec(ast::Stmt::Decl(ast::Decl::Var(Box::new(ast::VarDecl {
                        decls: vec![declarator],
                        ..var.clone()
                    }))));
                }
            }
            ast::Decl::Class(mut class) => {
                self.class_parts(&mut class.class);
                self.exec(ast::Stmt::Decl(ast::Decl::Class(class)));
            }
            other => self.exec(ast::Stmt::Decl(other)),
        }
    }

    fn for_loop(&mut self, s: ast::ForStmt, labels: Vec<String>) {
        let names = |s: &ast::ForStmt| {
            let mut names = Vec::new();
            if let Some(ast::VarDeclOrExpr::VarDecl(var)) = &s.init {
                let_names(var, &mut names);
            }
            Names::of(&names)
        };
        let copies = interp::copies_scope(&s);
        let copied = || copies.then(|| Op::CopyScope(names(&s)));
        let copies = [copied(), copied()];
        self.enter(Op::Enter(Vec::new(), names(&s)));
        match s.init {
            Some(ast::VarDeclOrExpr::VarDecl(var)) => self.declaration(ast::Decl::Var(var)),
            Some(ast::VarDeclOrExpr::Expr(init)) => self.effect(*init),
            None => {}
        }
        let [first, later] = copies;
        if let Some(copy) = first {
            self.push(copy);
        }
        let top = self.bound_label();
        let (update_at, end) = (self.label(), self.label());
        if let Some(test) = s.test {
            let test = self.expression(*test);
            self.push(Op::JumpIf(Box::new(test), Test::Falsy, end));
        }
        self.loop_body(labels, end, update_at, *s.body);
        self.bind(update_at);
        if let Some(copy) = later {
            self.push(copy);
        }
        if let Some(update) = s.update {
            self.effect(*update);
        }
        self.push(Op::Jump(top));
        self.depth -= 1;
        self.bind(end);
    }

    /// What a loop walks. The names of its head are already declared there.
    fn head_value(&mut self, right: ast::Expr, names: &Names) -> Slot {
        if names.0.is_empty() {
            return self.set(right);
        }
        self.enter(Op::Enter(Vec::new(), Names(names.0.clone())));
        let value = self.set(right);
        self.depth -= 1;
        value
    }

    /// Open the scope of one iteration with its value bound.
    fn iteration(&mut self, head: ast::ForHead, names: Names, value: Slot) {
        if suspends(&head) {
            self.unsupported("await or yield in the head of a loop");
        }
        self.enter(Op::Enter(Vec::new(), names));
        self.push(Op::BindHead(Box::new(head), value));
    }

    fn for_of(&mut self, s: ast::ForOfStmt, labels: Vec<String>) {
        let is_async = s.is_await;
        let names = head_names(&s.left);
        let iterable = self.head_value(*s.right, &names);
        let (iter, next, out, error) = (self.slot(), self.slot(), self.slot(), self.slot());
        self.push(Op::IterOpen {
            iterable,
            iter,
            next,
            is_async,
        });
        let top = self.bound_label();
        let (end, failed) = (self.label(), self.label());
        if is_async {
            self.push(Op::AsyncNext { iter, next, out });
            self.await_slot(out);
            self.push(Op::AsyncResult {
                result: out,
                done: end,
            });
        } else {
            self.push(Op::IterNext {
                iter,
                next,
                out,
                done: end,
            });
        }
        // `break` and `return` close the iterator, `continue` does not.
        let go_on = self.label();
        let broken = self.label();
        let outside = self.handler;
        self.exits.push(Exit::Close {
            iter,
            is_async,
            outside,
        });
        self.exits.push(Exit::Target {
            labels,
            plain: true,
            break_to: broken,
            continue_to: Some(go_on),
        });
        self.handle(failed, error);
        self.iteration(s.left, names, out);
        self.statement(*s.body, Vec::new());
        self.depth -= 1;
        self.handler = outside;
        self.exits.pop();
        self.bind(go_on);
        self.push(Op::Jump(top));
        self.bind(broken);
        self.exits.pop();
        self.close_iterator(iter, is_async);
        self.push(Op::Jump(end));
        self.bind(failed);
        if is_async {
            // Whatever closing does, the body's error is thrown.
            let (ignored, rethrow) = (self.slot(), self.label());
            let result = self.slot();
            self.handle(rethrow, ignored);
            self.push(Op::AsyncReturn {
                iter,
                out: result,
                missing: rethrow,
            });
            self.await_slot(result);
            self.handler = outside;
            self.bind(rethrow);
        } else {
            self.push(Op::IterClose {
                iter,
                error: Some(error),
            });
        }
        self.push(Op::Throw(error));
        self.bind(end);
    }

    fn switch(&mut self, s: ast::SwitchStmt, labels: Vec<String>) {
        let value = self.set(*s.discriminant);
        let end = self.label();
        let mut names = Vec::new();
        for case in &s.cases {
            lexical_names(&case.cons, &mut names);
        }
        let names = Names::of(&names);
        let mut functions = Vec::new();
        let mut cases = Vec::new();
        for case in s.cases {
            let (mut declared, body) = split_functions(case.cons);
            functions.append(&mut declared);
            cases.push((case.test, body, self.label()));
        }
        self.enter(Op::Enter(functions, names));
        let mut otherwise = end;
        for (test, _, label) in &mut cases {
            let Some(test) = test.take() else {
                otherwise = *label;
                continue;
            };
            let test = self.expression(*test);
            let equal = ast::Expr::Bin(ast::BinExpr {
                span: Default::default(),
                op: ast::BinaryOp::EqEqEq,
                left: read(value),
                right: Box::new(test),
            });
            self.push(Op::JumpIf(Box::new(equal), Test::Truthy, *label));
        }
        self.push(Op::Jump(otherwise));
        self.exits.push(Exit::Target {
            labels,
            plain: true,
            break_to: end,
            // `continue` belongs to a loop outside.
            continue_to: None,
        });
        for (_, body, label) in cases {
            self.bind(label);
            self.statements(body);
        }
        self.exits.pop();
        self.depth -= 1;
        self.bind(end);
    }

    fn try_statement(&mut self, s: ast::TryStmt) {
        let outside = self.handler;
        let (state, value) = (self.slot(), self.slot());
        let (entry, failed) = (self.label(), self.label());
        if s.finalizer.is_some() {
            self.exits.push(Exit::Finally {
                state,
                value,
                entry,
                outside,
                jumps: Vec::new(),
            });
            self.handle(failed, value);
        }
        let inside = self.handler;
        if let Some(handler) = s.handler {
            let (caught, error, end) = (self.label(), self.slot(), self.label());
            self.handle(caught, error);
            self.block(s.block);
            self.handler = inside;
            self.push(Op::Jump(end));
            self.bind(caught);
            let mut names = Vec::new();
            if let Some(param) = &handler.param {
                pattern_names(param, &mut names);
            }
            self.enter(Op::Enter(Vec::new(), Names::of(&names)));
            if let Some(param) = handler.param {
                if suspends(&param) {
                    self.unsupported("await or yield in a destructuring pattern");
                }
                self.push(Op::BindCatch(Box::new(param), error));
            }
            self.block(handler.body);
            self.depth -= 1;
            self.bind(end);
        } else {
            self.block(s.block);
        }
        let Some(finalizer) = s.finalizer else {
            return;
        };
        self.handler = outside;
        let Some(Exit::Finally { jumps, .. }) = self.exits.pop() else {
            unreachable!("pushed above");
        };
        self.push(Op::SetNumber(state, 0));
        self.push(Op::Jump(entry));
        self.bind(failed);
        self.push(Op::SetNumber(state, 1));
        self.bind(entry);
        self.block(finalizer);
        self.push(Op::EndFinally {
            state,
            value,
            jumps: jumps.iter().map(|(_, label)| *label).collect(),
        });
        let end = self.label();
        self.push(Op::Jump(end));
        for (jump, label) in jumps {
            self.bind(label);
            self.leave(jump);
        }
        self.bind(end);
    }
}

/// How a statement can end other than by running through.
#[derive(Default)]
struct Ends {
    returns: bool,
    /// A `break` or `continue` that goes to a statement outside.
    leaves: bool,
    loops: u32,
    breakable: u32,
    labels: Vec<String>,
}

fn scan(stmt: &ast::Stmt) -> Ends {
    let mut ends = Ends::default();
    stmt.visit_with(&mut ends);
    ends
}

impl Ends {
    fn within(&mut self, is_loop: bool, visit: impl FnOnce(&mut Self)) {
        self.breakable += 1;
        self.loops += u32::from(is_loop);
        visit(self);
        self.breakable -= 1;
        self.loops -= u32::from(is_loop);
    }

    fn jump(&mut self, label: Option<&ast::Ident>, targets: u32) {
        self.leaves |= match label {
            Some(name) => !self.labels.iter().any(|label| *label == *name.sym),
            None => targets == 0,
        };
    }
}

impl Visit for Ends {
    fn visit_expr(&mut self, _: &ast::Expr) {}
    fn visit_function(&mut self, _: &ast::Function) {}
    fn visit_class(&mut self, _: &ast::Class) {}

    fn visit_return_stmt(&mut self, _: &ast::ReturnStmt) {
        self.returns = true;
    }

    fn visit_break_stmt(&mut self, stmt: &ast::BreakStmt) {
        self.jump(stmt.label.as_ref(), self.breakable);
    }

    fn visit_continue_stmt(&mut self, stmt: &ast::ContinueStmt) {
        self.jump(stmt.label.as_ref(), self.loops);
    }

    fn visit_labeled_stmt(&mut self, stmt: &ast::LabeledStmt) {
        self.labels.push(stmt.label.sym.to_string());
        stmt.visit_children_with(self);
        self.labels.pop();
    }

    fn visit_switch_stmt(&mut self, stmt: &ast::SwitchStmt) {
        self.within(false, |ends| stmt.visit_children_with(ends));
    }

    fn visit_while_stmt(&mut self, stmt: &ast::WhileStmt) {
        self.within(true, |ends| stmt.visit_children_with(ends));
    }

    fn visit_do_while_stmt(&mut self, stmt: &ast::DoWhileStmt) {
        self.within(true, |ends| stmt.visit_children_with(ends));
    }

    fn visit_for_stmt(&mut self, stmt: &ast::ForStmt) {
        self.within(true, |ends| stmt.visit_children_with(ends));
    }

    fn visit_for_in_stmt(&mut self, stmt: &ast::ForInStmt) {
        self.within(true, |ends| stmt.visit_children_with(ends));
    }

    fn visit_for_of_stmt(&mut self, stmt: &ast::ForOfStmt) {
        self.within(true, |ends| stmt.visit_children_with(ends));
    }
}
