//! A class member keyed by a constant string is a named member.
//!
//! `const TypeId = "~lib/Thing"; class Thing { get [TypeId]() {...} }`: the
//! key is a string the module spells out, so the member is the one
//! `get ["~lib/Thing"]()` declares, which lowering names
//! (`helpers::literal_computed_key`). Left as an evaluated key it may be any
//! property: an accessor under it could answer every `this.x` of the class,
//! so no field access of the class could use a slot, and a field under it
//! keeps the class from having a layout.
//!
//! The rewrite is exact because the class stands in the statement list that
//! declares the constant, after it. No scope lies between the two, so the
//! name is that binding; the list runs in order, so the constant has its
//! value when the class is evaluated; and reading it has no other effect.

use std::collections::HashMap;

use swc_ecma_ast as ast;
use swc_ecma_visit::{Visit, VisitMut, VisitMutWith, VisitWith};

fn without_types(expr: &ast::Expr) -> &ast::Expr {
    match expr {
        ast::Expr::Paren(e) => without_types(&e.expr),
        ast::Expr::TsAs(e) => without_types(&e.expr),
        ast::Expr::TsSatisfies(e) => without_types(&e.expr),
        ast::Expr::TsTypeAssertion(e) => without_types(&e.expr),
        ast::Expr::TsConstAssertion(e) => without_types(&e.expr),
        e => e,
    }
}

/// The string literal `init` is, when a member may be named by it:
/// `["constructor"]` and `static ["prototype"]` are not the members those
/// names declare without brackets.
fn member_name(init: &ast::Expr) -> Option<&ast::Str> {
    match without_types(init) {
        ast::Expr::Lit(ast::Lit::Str(s)) => s
            .value
            .as_str()
            .is_some_and(|name| !matches!(name, "constructor" | "prototype"))
            .then_some(s),
        _ => None,
    }
}

/// Is a member of some class keyed by a bare name at all?
#[derive(Default)]
struct NamedKeys(bool);

impl Visit for NamedKeys {
    fn visit_class_member(&mut self, member: &ast::ClassMember) {
        self.0 |= member_key(member).is_some();
        member.visit_children_with(self);
    }
}

fn member_key(member: &ast::ClassMember) -> Option<&ast::Ident> {
    let key = match member {
        ast::ClassMember::Method(m) => &m.key,
        ast::ClassMember::ClassProp(p) => &p.key,
        _ => return None,
    };
    let ast::PropName::Computed(key) = key else {
        return None;
    };
    match &*key.expr {
        ast::Expr::Ident(name) => Some(name),
        _ => None,
    }
}

#[derive(Default)]
struct Rewrite {
    changed: bool,
}

/// The constants a statement list has declared so far.
type Constants = HashMap<String, ast::Str>;

impl Rewrite {
    fn class(&mut self, own_name: Option<&ast::Ident>, class: &mut ast::Class, known: &Constants) {
        for member in &mut class.body {
            let Some(name) = member_key(member) else {
                continue;
            };
            // A class expression's own name is a binding of its own.
            if own_name.is_some_and(|own| own.sym == name.sym) {
                continue;
            }
            let Some(value) = known.get(&*name.sym) else {
                continue;
            };
            let literal = ast::Str {
                span: name.span,
                value: value.value.clone(),
                raw: None,
            };
            let key = match member {
                ast::ClassMember::Method(m) => &mut m.key,
                ast::ClassMember::ClassProp(p) => &mut p.key,
                _ => continue,
            };
            if let ast::PropName::Computed(key) = key {
                *key.expr = ast::Expr::Lit(ast::Lit::Str(literal));
                self.changed = true;
            }
        }
    }

    fn declaration(&mut self, decl: &mut ast::Decl, known: &mut Constants) {
        match decl {
            ast::Decl::Class(c) => self.class(None, &mut c.class, known),
            ast::Decl::Var(var) => {
                for d in &mut var.decls {
                    let Some(init) = d.init.as_deref_mut() else {
                        continue;
                    };
                    if let ast::Expr::Class(c) = init {
                        self.class(c.ident.as_ref(), &mut c.class, known);
                    } else if var.kind == ast::VarDeclKind::Const
                        && let ast::Pat::Ident(name) = &d.name
                        && let Some(value) = member_name(init)
                    {
                        known.insert(name.id.sym.to_string(), value.clone());
                    }
                }
            }
            _ => {}
        }
    }
}

impl VisitMut for Rewrite {
    fn visit_mut_module_items(&mut self, items: &mut Vec<ast::ModuleItem>) {
        let mut known = Constants::new();
        for item in items.iter_mut() {
            match item {
                ast::ModuleItem::Stmt(ast::Stmt::Decl(decl)) => self.declaration(decl, &mut known),
                ast::ModuleItem::ModuleDecl(ast::ModuleDecl::ExportDecl(export)) => {
                    self.declaration(&mut export.decl, &mut known)
                }
                ast::ModuleItem::ModuleDecl(ast::ModuleDecl::ExportDefaultDecl(export)) => {
                    if let ast::DefaultDecl::Class(c) = &mut export.decl {
                        self.class(None, &mut c.class, &known);
                    }
                }
                _ => {}
            }
            item.visit_mut_children_with(self);
        }
    }

    fn visit_mut_stmts(&mut self, stmts: &mut Vec<ast::Stmt>) {
        let mut known = Constants::new();
        for stmt in stmts.iter_mut() {
            if let ast::Stmt::Decl(decl) = stmt {
                self.declaration(decl, &mut known);
            }
            stmt.visit_mut_children_with(self);
        }
    }
}

/// `module` with every member key that names a constant string of its
/// statement list written as that string. `None` when nothing changes.
pub(crate) fn name_constant_member_keys(module: &ast::Module) -> Option<ast::Module> {
    if !doe("constkey") {
        return None;
    }
    let mut named = NamedKeys::default();
    module.visit_with(&mut named);
    if !named.0 {
        return None;
    }
    let mut module = module.clone();
    let mut rewrite = Rewrite::default();
    module.visit_mut_with(&mut rewrite);
    rewrite.changed.then_some(module)
}

/// DOE switch: is `name` in `PERRY_DOE`? (Experiment branch only.)
fn doe(name: &str) -> bool {
    std::env::var("PERRY_DOE").is_ok_and(|on| on.split(',').any(|x| x == name))
}

#[cfg(test)]
#[path = "constant_member_keys_tests.rs"]
mod tests;
