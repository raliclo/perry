//! What the text of a function or class refers to, asked once per node.

use perry_parser::swc_ecma_ast as ast;
use swc_ecma_visit::{Visit, VisitWith};

/// Whether `expr` in callee position is the name `eval`.
fn is_eval(expr: &ast::Expr) -> bool {
    match expr {
        ast::Expr::Ident(ident) => ident.sym == "eval",
        ast::Expr::Paren(paren) => is_eval(&paren.expr),
        _ => false,
    }
}

/// Whether a function's own code, its arrow functions included, reads
/// `new.target`. A direct eval may.
pub(super) fn reads_new_target(params: &[ast::Pat], body: &super::InterpBody) -> bool {
    struct Scan(bool);
    impl Visit for Scan {
        fn visit_meta_prop_expr(&mut self, meta: &ast::MetaPropExpr) {
            self.0 |= meta.kind == ast::MetaPropKind::NewTarget;
        }

        fn visit_call_expr(&mut self, call: &ast::CallExpr) {
            self.0 |= matches!(&call.callee, ast::Callee::Expr(expr) if is_eval(expr));
            call.visit_children_with(self);
        }

        // These have a `new.target` of their own.
        fn visit_function(&mut self, _: &ast::Function) {}
        fn visit_constructor(&mut self, _: &ast::Constructor) {}
        fn visit_static_block(&mut self, _: &ast::StaticBlock) {}
        fn visit_private_prop(&mut self, _: &ast::PrivateProp) {}
        fn visit_class_prop(&mut self, prop: &ast::ClassProp) {
            prop.key.visit_with(self);
        }
    }
    let mut scan = Scan(false);
    params.visit_with(&mut scan);
    match body {
        super::InterpBody::Block(stmts) => stmts.visit_with(&mut scan),
        super::InterpBody::Expr(expr) => expr.visit_with(&mut scan),
        super::InterpBody::Steps(_) => unreachable!("asked of the text"),
    }
    scan.0
}

/// Whether `node` contains `super`, at any depth. A direct eval may.
pub(super) fn mentions_super(node: &impl VisitWith<MentionsSuper>) -> bool {
    let mut scan = MentionsSuper(false);
    node.visit_with(&mut scan);
    scan.0
}

pub(super) struct MentionsSuper(bool);

impl Visit for MentionsSuper {
    fn visit_expr(&mut self, expr: &ast::Expr) {
        if !self.0 {
            expr.visit_children_with(self);
        }
    }

    fn visit_super(&mut self, _: &ast::Super) {
        self.0 = true;
    }

    fn visit_call_expr(&mut self, call: &ast::CallExpr) {
        self.0 |= matches!(&call.callee, ast::Callee::Expr(expr) if is_eval(expr));
        call.visit_children_with(self);
    }
}

/// Whether `node` contains a function or class, or a direct eval that may:
/// something that can keep a scope alive.
pub(super) fn creates_functions(node: &impl VisitWith<CreatesFunctions>) -> bool {
    let mut scan = CreatesFunctions(false);
    node.visit_with(&mut scan);
    scan.0
}

pub(super) struct CreatesFunctions(bool);

impl Visit for CreatesFunctions {
    fn visit_expr(&mut self, expr: &ast::Expr) {
        if !self.0 {
            expr.visit_children_with(self);
        }
    }

    fn visit_function(&mut self, _: &ast::Function) {
        self.0 = true;
    }

    fn visit_arrow_expr(&mut self, _: &ast::ArrowExpr) {
        self.0 = true;
    }

    fn visit_class(&mut self, _: &ast::Class) {
        self.0 = true;
    }

    fn visit_call_expr(&mut self, call: &ast::CallExpr) {
        self.0 |= matches!(&call.callee, ast::Callee::Expr(expr) if is_eval(expr));
        call.visit_children_with(self);
    }
}

/// Whether the function contains a tagged template, at any depth.
pub(super) fn has_tagged_template(function: &super::InterpFn) -> bool {
    struct Scan(bool);
    impl Visit for Scan {
        fn visit_tagged_tpl(&mut self, _: &ast::TaggedTpl) {
            self.0 = true;
        }
    }
    let mut scan = Scan(false);
    function.params.visit_with(&mut scan);
    match &function.body {
        super::InterpBody::Block(stmts) => stmts.visit_with(&mut scan),
        super::InterpBody::Expr(expr) => expr.visit_with(&mut scan),
        super::InterpBody::Steps(_) => unreachable!("asked of the text"),
    }
    scan.0
}
