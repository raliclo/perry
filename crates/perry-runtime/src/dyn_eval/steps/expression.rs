//! Taking the suspensions out of an expression: [`Builder::expression`] pushes
//! what has to run first and returns an expression without any.

use perry_parser::swc_ecma_ast as ast;

use super::{Builder, DelegateMode, Leave, Op, Slot, Suspends, Test, is_slot, read, suspends};

/// How an operand that runs before a suspension is kept.
#[derive(Clone, Copy)]
enum Keep {
    Value,
    /// A computed key: the property key it gives.
    Key,
    /// `...value` of an array or of arguments: the list of what it gives.
    List,
    /// `...value` of an object literal: a copy.
    Copy,
    /// A template's value: its text.
    Text,
}

type Operand<'a> = (Keep, &'a mut Box<ast::Expr>);

impl Builder {
    /// Run `expr` now and keep its value.
    pub(super) fn set(&mut self, expr: ast::Expr) -> Slot {
        let expr = self.expression(expr);
        self.set_plain(expr)
    }

    fn set_plain(&mut self, expr: ast::Expr) -> Slot {
        let slot = self.slot();
        self.push(Op::Set(slot, Box::new(expr)));
        slot
    }

    /// Keep an operand's value for the time after a suspension.
    fn keep(&mut self, keep: Keep, expr: ast::Expr) -> ast::Expr {
        let inert = matches!(
            expr,
            ast::Expr::Lit(_)
                | ast::Expr::Fn(_)
                | ast::Expr::Arrow(_)
                | ast::Expr::PrivateName(_)
                | ast::Expr::Invalid(_)
        );
        if is_slot(&expr) || (inert && matches!(keep, Keep::Value)) {
            return expr;
        }
        let expr = Box::new(expr);
        let kept = match keep {
            Keep::Value => return *read(self.set_plain(*expr)),
            Keep::Key => {
                let out = self.slot();
                let (object, key) = (None, expr);
                self.push(Op::Key { object, key, out });
                return *read(out);
            }
            Keep::List => ast::Expr::Array(ast::ArrayLit {
                elems: vec![Some(ast::ExprOrSpread {
                    spread: Some(Default::default()),
                    expr,
                })],
                ..Default::default()
            }),
            Keep::Copy => ast::Expr::Object(ast::ObjectLit {
                props: vec![ast::PropOrSpread::Spread(ast::SpreadElement {
                    dot3_token: Default::default(),
                    expr,
                })],
                ..Default::default()
            }),
            Keep::Text => ast::Expr::Tpl(ast::Tpl {
                exprs: vec![expr],
                quasis: vec![ast::TplElement::default(), ast::TplElement::default()],
                ..Default::default()
            }),
        };
        *read(self.set_plain(kept))
    }

    pub(super) fn expression(&mut self, expr: ast::Expr) -> ast::Expr {
        if !suspends(&expr) {
            return expr;
        }
        match expr {
            ast::Expr::Await(e) => {
                let value = self.expression(*e.arg);
                *read(self.await_value(value))
            }
            ast::Expr::Yield(e) => {
                let value = match e.arg {
                    Some(arg) => self.expression(*arg),
                    None => undefined(),
                };
                let out = if e.delegate {
                    self.delegate(value)
                } else {
                    self.yield_value(value)
                };
                *read(out)
            }
            ast::Expr::Paren(e) => self.expression(*e.expr),
            ast::Expr::Seq(e) => {
                let mut last = undefined();
                let count = e.exprs.len();
                for (index, part) in e.exprs.into_iter().enumerate() {
                    last = self.expression(*part);
                    if index + 1 < count && !is_slot(&last) {
                        self.set_plain(std::mem::take(&mut last));
                    }
                }
                last
            }
            ast::Expr::Cond(e) => {
                let out = self.slot();
                let (alt, end) = (self.label(), self.label());
                let test = self.expression(*e.test);
                self.push(Op::JumpIf(Box::new(test), Test::Falsy, alt));
                self.set_slot(out, *e.cons);
                self.push(Op::Jump(end));
                self.bind(alt);
                self.set_slot(out, *e.alt);
                self.bind(end);
                *read(out)
            }
            ast::Expr::Bin(e) if e.op.precedence_logical().is_some() => {
                let out = self.slot();
                let end = self.label();
                let skip = e.op.precedence_logical().expect("checked");
                self.set_slot(out, *e.left);
                self.push(Op::JumpIf(read(out), skip, end));
                self.set_slot(out, *e.right);
                self.bind(end);
                *read(out)
            }
            ast::Expr::Assign(e) => self.assignment(e),
            ast::Expr::Call(e) => self.call(e),
            ast::Expr::OptChain(chain) => {
                let out = self.slot();
                let (none, end) = (self.label(), self.label());
                let (value, _) = self.chain(chain, none);
                self.push(Op::Set(out, Box::new(value)));
                self.push(Op::Jump(end));
                self.bind(none);
                self.push(Op::Set(out, Box::new(undefined())));
                self.bind(end);
                *read(out)
            }
            mut other => {
                self.operands(operands_of(&mut other));
                other
            }
        }
    }

    pub(super) fn set_slot(&mut self, slot: Slot, expr: ast::Expr) {
        let expr = self.expression(expr);
        self.push(Op::Set(slot, Box::new(expr)));
    }

    pub(super) fn await_value(&mut self, value: ast::Expr) -> Slot {
        let out = self.slot();
        self.push(Op::Await {
            value: Box::new(value),
            out,
        });
        out
    }

    /// Operands in evaluation order: all before the last suspension are kept.
    fn operands(&mut self, operands: Vec<Operand<'_>>) {
        let Some(last) = operands
            .iter()
            .rposition(|(_, expr)| suspends(expr.as_ref()))
        else {
            return;
        };
        for (index, (keep, slot)) in operands.into_iter().enumerate().take(last + 1) {
            let expr = self.expression(std::mem::take(&mut **slot));
            **slot = if index < last {
                self.keep(keep, expr)
            } else {
                expr
            };
        }
    }

    fn yield_value(&mut self, value: ast::Expr) -> Slot {
        let value = if self.kind == Suspends::AsyncGenerator {
            *read(self.await_value(value))
        } else {
            value
        };
        let out = self.slot();
        self.yield_step(value, None, out, None, |b| b.leave(Leave::Return(out)));
        out
    }

    /// Push a `yield`; `on_return` pushes what a `return()` of the caller does.
    fn yield_step(
        &mut self,
        value: ast::Expr,
        kind: Option<Slot>,
        out: Slot,
        on_throw: Option<super::Label>,
        on_return: impl FnOnce(&mut Self),
    ) {
        let (returned, on) = (self.label(), self.label());
        self.push(Op::Yield {
            value: Box::new(value),
            kind,
            out,
            on_return: returned,
            on_throw,
        });
        self.push(Op::Jump(on));
        self.bind(returned);
        on_return(self);
        self.bind(on);
    }

    /// `yield* value`.
    fn delegate(&mut self, value: ast::Expr) -> Slot {
        let is_async = self.kind == Suspends::AsyncGenerator;
        let iterable = self.set_plain(value);
        let (iter, next, sent) = (self.slot(), self.slot(), self.slot());
        let (out, kind) = (self.slot(), self.slot());
        self.push(Op::IterOpen {
            iterable,
            iter,
            next,
            is_async,
        });
        self.push(Op::Set(sent, Box::new(undefined())));
        let (on_throw, on_return, missing) = (self.label(), self.label(), self.label());
        let (result, give, done, returned) =
            (self.label(), self.label(), self.label(), self.label());
        let pull = |b: &mut Self, mode, done| {
            b.push(Op::Delegate {
                mode,
                iter,
                next,
                sent,
                out,
                kind,
                is_async,
                missing,
            });
            if mode == DelegateMode::Throw {
                b.push(Op::Jump(result));
                return;
            }
            if mode == DelegateMode::Next {
                b.bind(result);
            }
            if is_async {
                b.await_slot(out);
            }
            b.push(Op::DelegateResult {
                result: out,
                kind,
                is_async,
                done,
            });
        };
        let again = self.bound_label();
        pull(self, DelegateMode::Next, done);
        self.bind(give);
        self.yield_step(*read(out), Some(kind), sent, Some(on_throw), |b| {
            b.push(Op::Jump(on_return));
        });
        self.push(Op::Jump(again));
        self.bind(on_throw);
        pull(self, DelegateMode::Throw, done);
        self.bind(on_return);
        pull(self, DelegateMode::Return, returned);
        self.push(Op::Jump(give));
        self.bind(returned);
        self.leave(Leave::Return(out));
        self.bind(missing);
        self.leave(Leave::Return(sent));
        self.bind(done);
        out
    }

    /// The callee is read before the arguments, a member of nothing throws
    /// before they run.
    fn call(&mut self, mut call: ast::CallExpr) -> ast::Expr {
        if let ast::Callee::Expr(callee) = &mut call.callee
            && call.args.iter().any(|arg| suspends(&arg.expr))
        {
            strip_parens(callee);
            let text = callee.clone();
            if let ast::Expr::Member(member) = &mut **callee {
                self.keep_reference(member);
                self.convert_key(member);
                let object = member.obj.clone();
                let callee = self.set_plain(ast::Expr::Member(member.clone()));
                self.operands(call.args.iter_mut().map(argument).collect());
                let out = self.slot();
                self.push(Op::Method {
                    callee,
                    object,
                    call: Box::new(call),
                    text,
                    out,
                });
                return *read(out);
            }
            if !called_by_name(callee) {
                let callee = std::mem::take(&mut **callee);
                let (callee, this) = if suspends(&callee) && callee.is_opt_chain() {
                    self.whole_chain(callee)
                } else {
                    let expr = Box::new(self.expression(callee));
                    let (callee, this) = (self.slot(), self.slot());
                    self.push(Op::Callee { expr, callee, this });
                    (callee, this)
                };
                return self.call_slot(callee, this, call.args, text);
            }
        }
        let mut call = ast::Expr::Call(call);
        self.operands(operands_of(&mut call));
        call
    }

    fn call_slot(
        &mut self,
        callee: Slot,
        this: Slot,
        mut args: Vec<ast::ExprOrSpread>,
        text: Box<ast::Expr>,
    ) -> ast::Expr {
        self.operands(args.iter_mut().map(argument).collect());
        let out = self.slot();
        self.push(Op::Call {
            callee,
            this,
            args,
            text,
            out,
        });
        *read(out)
    }

    /// The value of an optional chain and the `this` of a call of it.
    fn whole_chain(&mut self, chain: ast::Expr) -> (Slot, Slot) {
        let (value, this) = (self.slot(), self.slot());
        let (none, end) = (self.label(), self.label());
        let (found, object) = self.chain_part(chain, none);
        self.push(Op::Set(value, Box::new(found)));
        let object = object.unwrap_or_else(undefined);
        self.push(Op::Set(this, Box::new(object)));
        self.push(Op::Jump(end));
        self.bind(none);
        self.push(Op::Set(value, Box::new(undefined())));
        self.push(Op::Set(this, Box::new(undefined())));
        self.bind(end);
        (value, this)
    }

    /// Run the object and the key of a member access once, now.
    fn keep_reference(&mut self, member: &mut ast::MemberExpr) {
        let object = self.expression(std::mem::take(&mut *member.obj));
        *member.obj = self.keep(Keep::Value, object);
        if let ast::MemberProp::Computed(key) = &mut member.prop {
            let value = self.expression(std::mem::take(&mut *key.expr));
            *key.expr = self.keep(Keep::Value, value);
        }
    }

    /// A call uses the kept key twice, and an object's conversion runs code:
    /// convert it once.
    fn convert_key(&mut self, member: &mut ast::MemberExpr) {
        if let ast::MemberProp::Computed(key) = &mut member.prop
            && is_slot(&key.expr)
        {
            let out = self.slot();
            self.push(Op::Key {
                object: Some(member.obj.clone()),
                key: std::mem::replace(&mut key.expr, read(out)),
                out,
            });
        }
    }

    fn assignment(&mut self, assign: ast::AssignExpr) -> ast::Expr {
        let ast::AssignExpr {
            op, left, right, ..
        } = assign;
        let mut left = match left {
            ast::AssignTarget::Simple(target) => target,
            ast::AssignTarget::Pat(pattern) => {
                if suspends(&pattern) {
                    self.unsupported("await or yield in a destructuring pattern");
                    return undefined();
                }
                let right = self.expression(*right);
                return assign_expr(ast::AssignTarget::Pat(pattern), right);
            }
        };
        while let ast::SimpleAssignTarget::Paren(paren) = left {
            match ast::SimpleAssignTarget::try_from(paren.expr) {
                Ok(inner) => left = inner,
                Err(_) => {
                    self.unsupported("assignment to this target form");
                    return undefined();
                }
            }
        }
        // The target's parts run once, before the value.
        let read_target = match &mut left {
            ast::SimpleAssignTarget::Ident(name) => ast::Expr::Ident(name.id.clone()),
            ast::SimpleAssignTarget::Member(member) => {
                self.keep_reference(member);
                ast::Expr::Member(member.clone())
            }
            ast::SimpleAssignTarget::SuperProp(prop) => {
                if let ast::SuperProp::Computed(key) = &mut prop.prop {
                    let value = self.expression(std::mem::take(&mut *key.expr));
                    *key.expr = self.keep(Keep::Value, value);
                }
                ast::Expr::SuperProp(prop.clone())
            }
            _ => {
                self.unsupported("assignment to this target form");
                return undefined();
            }
        };
        let target = ast::AssignTarget::Simple(left);
        let skip = match op {
            ast::AssignOp::Assign => {
                let right = self.expression(*right);
                return assign_expr(target, right);
            }
            ast::AssignOp::AndAssign => Test::Falsy,
            ast::AssignOp::OrAssign => Test::Truthy,
            ast::AssignOp::NullishAssign => Test::Present,
            _ => {
                let current = self.set_plain(read_target);
                let right = self.expression(*right);
                let value = ast::Expr::Bin(ast::BinExpr {
                    span: Default::default(),
                    op: op.to_update().expect("a compound assignment"),
                    left: read(current),
                    right: Box::new(right),
                });
                return assign_expr(target, value);
            }
        };
        let out = self.set_plain(read_target);
        let end = self.label();
        self.push(Op::JumpIf(read(out), skip, end));
        let right = self.expression(*right);
        self.push(Op::Set(out, Box::new(assign_expr(target, right))));
        self.bind(end);
        *read(out)
    }

    /// A link of an optional chain and the `this` of a call of it. `none` is
    /// where a `?.` without a value goes.
    fn chain(
        &mut self,
        chain: ast::OptChainExpr,
        none: super::Label,
    ) -> (ast::Expr, Option<ast::Expr>) {
        match *chain.base {
            ast::OptChainBase::Member(member) => {
                let (object, _) = self.chain_part(*member.obj, none);
                let object = self.keep(Keep::Value, object);
                if chain.optional {
                    self.push(Op::JumpIf(Box::new(object.clone()), Test::Nullish, none));
                }
                self.chain_member(object, member.prop)
            }
            ast::OptChainBase::Call(call) => {
                let text = call.callee.clone();
                let (callee, this) = self.chain_part(*call.callee, none);
                let callee = self.set_plain(callee);
                let this = self.set_plain(this.unwrap_or_else(undefined));
                if chain.optional {
                    self.push(Op::JumpIf(read(callee), Test::Nullish, none));
                }
                (self.call_slot(callee, this, call.args, text), None)
            }
        }
    }

    fn chain_part(
        &mut self,
        expr: ast::Expr,
        none: super::Label,
    ) -> (ast::Expr, Option<ast::Expr>) {
        match expr {
            ast::Expr::OptChain(chain) => self.chain(chain, none),
            ast::Expr::Member(member) => {
                let object = self.expression(*member.obj);
                let object = self.keep(Keep::Value, object);
                self.chain_member(object, member.prop)
            }
            ast::Expr::SuperProp(_) => {
                let this = ast::Expr::This(ast::ThisExpr {
                    span: Default::default(),
                });
                (self.expression(expr), Some(this))
            }
            other => (self.expression(other), None),
        }
    }

    fn chain_member(
        &mut self,
        object: ast::Expr,
        mut prop: ast::MemberProp,
    ) -> (ast::Expr, Option<ast::Expr>) {
        if let ast::MemberProp::Computed(key) = &mut prop {
            *key.expr = self.expression(std::mem::take(&mut *key.expr));
        }
        let member = ast::Expr::Member(ast::MemberExpr {
            span: Default::default(),
            obj: Box::new(object.clone()),
            prop,
        });
        (member, Some(object))
    }
}

pub(super) fn undefined() -> ast::Expr {
    ast::Expr::Unary(ast::UnaryExpr {
        span: Default::default(),
        op: ast::UnaryOp::Void,
        arg: Box::new(ast::Expr::Lit(ast::Lit::Num(0.0.into()))),
    })
}

fn assign_expr(left: ast::AssignTarget, right: ast::Expr) -> ast::Expr {
    ast::Expr::Assign(ast::AssignExpr {
        span: Default::default(),
        op: ast::AssignOp::Assign,
        left,
        right: Box::new(right),
    })
}

/// When a logical operator leaves out its right side.
trait Logical {
    fn precedence_logical(self) -> Option<Test>;
}

impl Logical for ast::BinaryOp {
    fn precedence_logical(self) -> Option<Test> {
        match self {
            ast::BinaryOp::LogicalAnd => Some(Test::Falsy),
            ast::BinaryOp::LogicalOr => Some(Test::Truthy),
            ast::BinaryOp::NullishCoalescing => Some(Test::Present),
            _ => None,
        }
    }
}

fn argument(arg: &mut ast::ExprOrSpread) -> Operand<'_> {
    let keep = if arg.spread.is_some() {
        Keep::List
    } else {
        Keep::Value
    };
    (keep, &mut arg.expr)
}

fn key_operand(key: &mut ast::PropName) -> Option<Operand<'_>> {
    match key {
        ast::PropName::Computed(key) => Some((Keep::Key, &mut key.expr)),
        _ => None,
    }
}

/// The parts of `expr` that run before it does, in their order.
fn operands_of(expr: &mut ast::Expr) -> Vec<Operand<'_>> {
    let mut out: Vec<Operand<'_>> = Vec::new();
    match expr {
        ast::Expr::Bin(e) => {
            out.push((Keep::Value, &mut e.left));
            out.push((Keep::Value, &mut e.right));
        }
        ast::Expr::Unary(e) => out.push((Keep::Value, &mut e.arg)),
        ast::Expr::Update(e) => {
            strip_parens(&mut e.arg);
            reference_operands(&mut e.arg, &mut out);
        }
        ast::Expr::Member(_) | ast::Expr::SuperProp(_) => {
            reference_parts(expr, &mut out);
        }
        ast::Expr::New(e) => {
            // `new Error(…)` by its global name has a path of its own.
            if !matches!(e.callee.as_ref(), ast::Expr::Ident(_)) {
                out.push((Keep::Value, &mut e.callee));
            }
            out.extend(e.args.iter_mut().flatten().map(argument));
        }
        ast::Expr::Call(e) => {
            if let ast::Callee::Expr(callee) = &mut e.callee {
                strip_parens(callee);
                reference_operands(callee, &mut out);
            }
            out.extend(e.args.iter_mut().map(argument));
        }
        ast::Expr::Array(e) => out.extend(e.elems.iter_mut().flatten().map(argument)),
        ast::Expr::Tpl(e) => out.extend(e.exprs.iter_mut().map(|part| (Keep::Text, part))),
        ast::Expr::TaggedTpl(e) => {
            strip_parens(&mut e.tag);
            reference_operands(&mut e.tag, &mut out);
            out.extend(e.tpl.exprs.iter_mut().map(|part| (Keep::Value, part)));
        }
        ast::Expr::Object(e) => {
            for prop in &mut e.props {
                object_operands(prop, &mut out);
            }
        }
        ast::Expr::Class(e) => out.extend(class_operands(&mut e.class)),
        _ => unreachable!("no other expression has operands that suspend"),
    }
    out
}

/// These two are found by their names.
fn called_by_name(callee: &ast::Expr) -> bool {
    matches!(callee, ast::Expr::Ident(name) if matches!(&*name.sym, "eval" | "Function"))
}

fn strip_parens(expr: &mut Box<ast::Expr>) {
    while let ast::Expr::Paren(paren) = &mut **expr {
        *expr = std::mem::take(&mut paren.expr);
    }
}

/// The parts of a callee or an update target: of a member access what comes
/// before the access, so that it stays one.
fn reference_operands<'a>(expr: &'a mut Box<ast::Expr>, out: &mut Vec<Operand<'a>>) {
    match &**expr {
        ast::Expr::Member(_) | ast::Expr::SuperProp(_) => reference_parts(expr, out),
        ast::Expr::Ident(_) => {}
        _ => out.push((Keep::Value, expr)),
    }
}

fn reference_parts<'a>(expr: &'a mut ast::Expr, out: &mut Vec<Operand<'a>>) {
    match expr {
        ast::Expr::Member(e) => {
            out.push((Keep::Value, &mut e.obj));
            if let ast::MemberProp::Computed(key) = &mut e.prop {
                out.push((Keep::Value, &mut key.expr));
            }
        }
        ast::Expr::SuperProp(e) => {
            if let ast::SuperProp::Computed(key) = &mut e.prop {
                out.push((Keep::Value, &mut key.expr));
            }
        }
        _ => unreachable!("a member access"),
    }
}

fn object_operands<'a>(prop: &'a mut ast::PropOrSpread, out: &mut Vec<Operand<'a>>) {
    let prop = match prop {
        ast::PropOrSpread::Spread(spread) => {
            out.push((Keep::Copy, &mut spread.expr));
            return;
        }
        ast::PropOrSpread::Prop(prop) => &mut **prop,
    };
    if let ast::Prop::Shorthand(name) = prop {
        *prop = ast::Prop::KeyValue(ast::KeyValueProp {
            key: ast::PropName::Ident(name.clone().into()),
            value: Box::new(ast::Expr::Ident(name.clone())),
        });
    }
    match prop {
        ast::Prop::KeyValue(kv) => {
            out.extend(key_operand(&mut kv.key));
            out.push((Keep::Value, &mut kv.value));
        }
        ast::Prop::Getter(p) => out.extend(key_operand(&mut p.key)),
        ast::Prop::Setter(p) => out.extend(key_operand(&mut p.key)),
        ast::Prop::Method(p) => out.extend(key_operand(&mut p.key)),
        ast::Prop::Shorthand(_) | ast::Prop::Assign(_) => {}
    }
}

/// The heritage and the computed keys of a class.
fn class_operands(class: &mut ast::Class) -> Vec<Operand<'_>> {
    let mut out: Vec<Operand<'_>> = Vec::new();
    if let Some(parent) = &mut class.super_class {
        out.push((Keep::Value, parent));
    }
    for member in &mut class.body {
        out.extend(match member {
            ast::ClassMember::Method(m) => key_operand(&mut m.key),
            ast::ClassMember::ClassProp(m) => key_operand(&mut m.key),
            _ => None,
        });
    }
    out
}

impl Builder {
    pub(super) fn class_parts(&mut self, class: &mut ast::Class) {
        self.operands(class_operands(class));
    }
}
