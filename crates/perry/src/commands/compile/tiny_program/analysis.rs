//! Closed allowlist over the original AST, before folding or builtin lowering.
//! Adding an expression requires proving both its value and absence of effects.
use std::collections::{HashMap, HashSet};

use swc_ecma_ast::{
    Callee, Decl, Expr, FnDecl, Lit, MemberProp, Module, ModuleItem, Pat, Stmt, VarDecl,
    VarDeclKind,
};

const MAX_BYTES: usize = 1024 * 1024;
const MAX_DEPTH: usize = 64;
/// Statements evaluated inside calls: a chain of functions that each call the
/// next one twice would otherwise take exponential time.
const MAX_STEPS: usize = 65536;

type Strings = HashMap<String, Vec<u16>>;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Output {
    pub fd: u8,
    pub bytes: Vec<u8>,
}

/// Only this module can construct the proof consumed by minimal codegen.
#[derive(Debug)]
pub(super) struct ProvenProgram {
    outputs: Vec<Output>,
}

impl ProvenProgram {
    pub(super) fn outputs(&self) -> &[Output] {
        &self.outputs
    }
}

pub(super) fn analyze(source: &str, filename: &str) -> Result<ProvenProgram, &'static str> {
    if source.len() > MAX_BYTES {
        return Err("source exceeds tiny analysis limit");
    }
    let mut cache = perry_diagnostics::SourceCache::new();
    let parsed = perry_parser::parse_typescript_with_cache(source, filename, &mut cache)
        .map_err(|_| "source did not parse cleanly")?;
    if !parsed.diagnostics.is_empty() {
        return Err("parser recovery requires normal compilation");
    }
    analyze_module(&parsed.module)
}

fn analyze_module(module: &Module) -> Result<ProvenProgram, &'static str> {
    let mut statements = Vec::with_capacity(module.body.len());
    let mut functions = HashMap::new();
    for item in &module.body {
        match item {
            ModuleItem::Stmt(Stmt::Decl(Decl::Fn(declaration))) => {
                let body = plain_function_body(declaration)?;
                let name = declaration.ident.sym.to_string();
                if name == "console" || functions.insert(name, body).is_some() {
                    return Err("shadowed console or duplicate function");
                }
            }
            ModuleItem::Stmt(stmt) => statements.push(stmt),
            _ => return Err("imports and exports require normal compilation"),
        }
    }
    let mut evaluator = Evaluator {
        functions,
        active: Vec::new(),
        called: HashSet::new(),
        steps: 0,
        retained_bytes: 0,
        outputs: Vec::new(),
    };
    evaluator.run(statements, &mut Scope::default())?;
    // Only a called body was checked statement by statement.
    if evaluator.called.len() != evaluator.functions.len() {
        return Err("a function is never called");
    }
    Ok(ProvenProgram {
        outputs: evaluator.outputs,
    })
}

/// The body of `function f() { … }`: no parameters, not async, not a generator.
fn plain_function_body(declaration: &FnDecl) -> Result<&[Stmt], &'static str> {
    let function = &declaration.function;
    if declaration.declare
        || function.is_async
        || function.is_generator
        || !function.params.is_empty()
        || !function.decorators.is_empty()
        || function.type_params.is_some()
    {
        return Err("function is outside the proven subset");
    }
    let body = function.body.as_ref().ok_or("function without a body")?;
    Ok(&body.stmts)
}

/// The string bindings one body can read. The module scope has no `module`.
#[derive(Default)]
struct Scope<'a> {
    module: Option<&'a Strings>,
    /// Every name the function body declares: it hides the module's binding
    /// from the start of the body, before its initializer has run (TDZ).
    declared: HashSet<String>,
    strings: Strings,
}

impl Scope<'_> {
    fn get(&self, name: &str) -> Option<&Vec<u16>> {
        self.strings.get(name).or_else(|| {
            let module = self.module.filter(|_| !self.declared.contains(name))?;
            module.get(name)
        })
    }
}

/// Runs the program's straight-line statements in evaluation order. A call
/// evaluates the callee's body where it happens, with the module bindings
/// initialized so far.
struct Evaluator<'a> {
    functions: HashMap<String, &'a [Stmt]>,
    active: Vec<String>,
    called: HashSet<String>,
    steps: usize,
    retained_bytes: usize,
    outputs: Vec<Output>,
}

impl<'a> Evaluator<'a> {
    fn run(
        &mut self,
        statements: impl IntoIterator<Item = &'a Stmt>,
        scope: &mut Scope<'_>,
    ) -> Result<(), &'static str> {
        for stmt in statements {
            match stmt {
                Stmt::Empty(_) => {}
                Stmt::Decl(Decl::Var(var)) if var.kind == VarDeclKind::Const && !var.declare => {
                    self.declare(var, scope)?;
                }
                Stmt::Expr(stmt) => self.expression(&stmt.expr, scope)?,
                _ => return Err("statement is outside the proven subset"),
            }
        }
        Ok(())
    }

    fn declare(&mut self, var: &VarDecl, scope: &mut Scope<'_>) -> Result<(), &'static str> {
        for decl in &var.decls {
            let name = binding_name(&decl.name)?;
            // Reject even a later lexical declaration: the receiver
            // would be in its TDZ at an earlier console call.
            if name == "console"
                || scope.strings.contains_key(name)
                || (scope.module.is_none() && self.functions.contains_key(name))
            {
                return Err("shadowed console or duplicate lexical binding");
            }
            let expr = decl.init.as_deref().ok_or("uninitialized binding")?;
            let value = constant_string(expr, scope, 0)?;
            charge(&mut self.retained_bytes, value.len())?;
            scope.strings.insert(name.to_string(), value);
        }
        Ok(())
    }

    fn expression(&mut self, expr: &'a Expr, scope: &Scope<'_>) -> Result<(), &'static str> {
        if matches!(expr, Expr::Lit(Lit::Str(_))) {
            return Ok(()); // Directives / effect-free string expression.
        }
        let Expr::Call(call) = expr else {
            return Err("expression is outside the proven subset");
        };
        let Callee::Expr(callee) = &call.callee else {
            return Err("unknown callee");
        };
        if let Expr::Ident(id) = callee.as_ref() {
            if !call.args.is_empty() || call.type_args.is_some() {
                return Err("function call with arguments");
            }
            return self.call(&id.sym, scope);
        }
        let Expr::Member(member) = callee.as_ref() else {
            return Err("unknown callee");
        };
        if !matches!(member.obj.as_ref(), Expr::Ident(id) if id.sym == *"console") {
            return Err("console receiver is not the original builtin");
        }
        let MemberProp::Ident(property) = &member.prop else {
            return Err("computed console access is not proven");
        };
        let fd = match property.sym.as_ref() {
            "log" => 1,
            "error" => 2,
            _ => return Err("console method is outside the proven subset"),
        };
        if call.args.len() != 1 || call.args[0].spread.is_some() {
            return Err("console requires one constant string argument");
        }
        let value = constant_string(&call.args[0].expr, scope, 0)?;
        let mut bytes = String::from_utf16_lossy(&value).into_bytes();
        bytes.push(b'\n');
        charge(&mut self.retained_bytes, bytes.len())?;
        self.outputs.push(Output { fd, bytes });
        Ok(())
    }

    fn call(&mut self, name: &str, scope: &Scope<'_>) -> Result<(), &'static str> {
        if scope.declared.contains(name) {
            return Err("callee is a local binding");
        }
        let body = *self.functions.get(name).ok_or("unknown callee")?;
        if self.active.iter().any(|active| active == name) || self.active.len() >= MAX_DEPTH {
            return Err("recursive call");
        }
        self.steps += body.len() + 1;
        if self.steps > MAX_STEPS {
            return Err("calls exceed tiny analysis limit");
        }
        let mut local = Scope {
            module: Some(scope.module.unwrap_or(&scope.strings)),
            ..Scope::default()
        };
        for stmt in body {
            if let Stmt::Decl(Decl::Var(var)) = stmt {
                for decl in &var.decls {
                    local.declared.insert(binding_name(&decl.name)?.to_string());
                }
            }
        }
        self.called.insert(name.to_string());
        self.active.push(name.to_string());
        self.run(body, &mut local)?;
        self.active.pop();
        Ok(())
    }
}

fn binding_name(pattern: &Pat) -> Result<&str, &'static str> {
    match pattern {
        Pat::Ident(binding) => Ok(&binding.id.sym),
        _ => Err("destructuring is outside the proven subset"),
    }
}

fn charge(total: &mut usize, bytes: usize) -> Result<(), &'static str> {
    *total = total
        .checked_add(bytes)
        .ok_or("constant storage overflow")?;
    if *total > MAX_BYTES {
        return Err("constant storage exceeds tiny analysis limit");
    }
    Ok(())
}

fn constant_string(expr: &Expr, scope: &Scope<'_>, depth: usize) -> Result<Vec<u16>, &'static str> {
    if depth >= MAX_DEPTH {
        return Err("expression exceeds tiny analysis depth");
    }
    let value = match expr {
        Expr::Lit(Lit::Str(s)) => s.value.as_wtf8().to_ill_formed_utf16().collect(),
        Expr::Ident(id) => scope
            .get(id.sym.as_ref())
            .cloned()
            .ok_or("string binding is not initialized and proven")?,
        Expr::Tpl(template) => {
            let mut text = Vec::new();
            let mut size = 0;
            for (index, quasi) in template.quasis.iter().enumerate() {
                let part: Vec<u16> = quasi
                    .cooked
                    .as_ref()
                    .ok_or("uncooked template")?
                    .as_wtf8()
                    .to_ill_formed_utf16()
                    .collect();
                charge(&mut size, part.len())?;
                text.extend_from_slice(&part);
                if let Some(expr) = template.exprs.get(index) {
                    let part = constant_string(expr, scope, depth + 1)?;
                    charge(&mut size, part.len())?;
                    text.extend_from_slice(&part);
                }
            }
            text
        }
        Expr::Paren(p) => constant_string(&p.expr, scope, depth + 1)?,
        Expr::TsAs(p) => constant_string(&p.expr, scope, depth + 1)?,
        Expr::TsTypeAssertion(p) => constant_string(&p.expr, scope, depth + 1)?,
        Expr::TsNonNull(p) => constant_string(&p.expr, scope, depth + 1)?,
        Expr::TsSatisfies(p) => constant_string(&p.expr, scope, depth + 1)?,
        _ => return Err("argument is not a proven effect-free string"),
    };
    if value.len() > MAX_BYTES {
        return Err("string exceeds tiny analysis limit");
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proves_empty_and_constant_template_output() {
        assert!(analyze("// empty\n;", "app.ts")
            .unwrap()
            .outputs()
            .is_empty());
        let plan = analyze(
            "const who = 'world'; const greeting = `hello, ${who}`; console.log(greeting); console.error('done');",
            "app.ts",
        ).unwrap();
        assert_eq!(
            plan.outputs(),
            &[
                Output {
                    fd: 1,
                    bytes: b"hello, world\n".to_vec()
                },
                Output {
                    fd: 2,
                    bytes: b"done\n".to_vec()
                },
            ]
        );
    }

    fn texts(source: &str) -> Vec<String> {
        let plan = analyze(source, "app.ts").unwrap();
        let text = |o: &Output| String::from_utf8(o.bytes.clone()).unwrap();
        plan.outputs().iter().map(text).collect()
    }

    #[test]
    fn a_called_function_runs_where_it_is_called() {
        // The program of issue 13800.
        assert_eq!(
            texts(
                "function main(): void {\n    console.log(\"Hello from Perry!\");\n}\n\nmain();\n"
            ),
            ["Hello from Perry!\n"]
        );
        // Hoisted, called twice, nested, with a local that hides a module binding.
        assert_eq!(
            texts(
                "a(); const s = 'module'; b(); a(); \
                 function a() { 'use strict'; const s = 'local'; console.log(s); } \
                 function b() { console.log(`${s}!`); a(); }"
            ),
            ["local\n", "module!\n", "local\n", "local\n"]
        );
    }

    #[test]
    fn a_call_that_may_throw_or_not_end_falls_back() {
        for source in [
            // A module binding or a local read in its TDZ.
            "f(); const s = 'a'; function f() { console.log(s); }",
            "const s = 'a'; f(); function f() { console.log(s); const s = 'b'; }",
            // The callee is a string, or not declared.
            "const g = 'a'; g();",
            "function f() { const g = 'a'; g(); } function g() {} f(); g();",
            "missing();",
            "function f() { f(); } f();",
            "function f() { g(); } function g() { f(); } f();",
            "function f() { throw 'a'; } f();",
        ] {
            assert!(analyze(source, "app.ts").is_err(), "admitted {source}");
        }
    }

    #[test]
    fn repeated_calls_are_bounded() {
        let mut source = String::from("function f0() {} f20();");
        for i in 1..=20 {
            source.push_str(&format!(
                "function f{i}() {{ f{}(); f{}(); }}",
                i - 1,
                i - 1
            ));
        }
        assert!(analyze(&source, "app.ts").is_err());
        let (body, calls) = (";".repeat(10_000), "f();".repeat(100));
        assert!(analyze(&format!("function f() {{ {body} }} {calls}"), "app.ts").is_err());
    }

    #[test]
    fn preserves_bytes_and_erased_string_assertions() {
        let plan = analyze(r#"console.log(('a\0%\n🦀\uD800' as string)!);"#, "app.ts").unwrap();
        assert_eq!(plan.outputs()[0].bytes, "a\0%\n🦀�\n".as_bytes());
    }

    #[test]
    fn template_substitution_preserves_surrogate_pairs() {
        let plan = analyze(
            r#"const low = '\uDC00'; console.log(`\uD800${low}`);"#,
            "app.ts",
        )
        .unwrap();
        assert_eq!(plan.outputs()[0].bytes, "𐀀\n".as_bytes());
    }

    #[test]
    fn every_unproven_construct_falls_back() {
        let sources = [
            "let s = 'a'; console.log(s);",
            "var s = 'a'; console.log(s);",
            "const console = 'fake'; console.log('a');",
            "console.log('a'); const console = 'fake';",
            "console.log('a'); function console() {}",
            "console.log('a'); var console;",
            "const {log} = console; log('a');",
            "const c = console; c.log('a');",
            "console['log']('a');",
            "console.log?.('a');",
            "console?.log('a');",
            "console.log = () => {}; console.log('a');",
            "console.log((console.log = () => {}, 'a'));",
            "console.log({ get x() { return 'a'; } });",
            "console.log('a', 'b');",
            "console.log(...['a']);",
            "console.log(42);",
            "console.log(`n=${42}`);",
            "console.log('a' + 'b');",
            "console.log(s); const s = 'a';",
            "const s = s;",
            "const s = 'a'; const s = 'b';",
            "const s = 'a'; s = 'b';",
            "console.log(String('a'));",
            "globalThis.console.log('a');",
            "import 'node:fs'; console.log('a');",
            "import type {T} from './t';",
            "export const s = 'a';",
            "export {};",
            "function unused() {}",
            "function f(x) {} f();",
            "function f() {} f('a');",
            "function f() {} f?.();",
            "function f() {} new f();",
            "function f() {} console.log(f);",
            "function f() {} function f() {} f();",
            "function f() {} const f = 'a'; f();",
            "function f() { return; } f();",
            "function f() { var s = 'a'; } f();",
            "function f() { function g() {} g(); } f();",
            "function f() { const console = 'a'; } f();",
            "async function f() {} f();",
            "function* f() {} f();",
            "function f(): void; function f() {} f();",
            "export function f() {} f();",
            "const f = function () {}; f();",
            "if (false) { new Promise(() => {}); } console.log('a');",
            "while (false) { const x = []; }",
            "for (;;) { const x = {}; }",
            "class C {}",
            "const f = () => 'a';",
            "const x = [];",
            "Promise.resolve('a');",
            "queueMicrotask(() => {});",
            "setTimeout(() => {}, 0);",
            "process.on('exit', () => {});",
            "process.argv;",
            "eval('');",
            "new Function('return this')();",
            "import('node:fs');",
            "throw 'a';",
            "try { console.log('a'); } catch {}",
            "using x = null;",
            "await Promise.resolve();",
            "namespace N {}",
            "interface T {}",
            "declare const x: string;",
            "debugger;",
        ];
        for source in sources {
            assert!(
                analyze(source, "app.ts").is_err(),
                "incorrectly admitted {source}"
            );
        }
    }

    #[test]
    fn escaped_identifiers_do_not_hide_receiver_shadowing() {
        assert!(analyze(r#"const \u0063onsole = 'x'; console.log('a');"#, "app.ts").is_err());
        assert!(analyze(r#"console.log('a'); const \u0063onsole = 'x';"#, "app.ts").is_err());
        assert_eq!(
            analyze(r#"\u0063onsole.log('a');"#, "app.ts")
                .unwrap()
                .outputs()[0]
                .bytes,
            b"a\n"
        );
    }

    #[test]
    fn expansion_is_bounded() {
        let mut source = String::from("const s0 = 'abcdefgh';");
        for i in 1..20 {
            source.push_str(&format!("const s{i} = `${{s{}}}${{s{}}}`;", i - 1, i - 1));
        }
        assert!(analyze(&source, "app.ts").is_err());
    }
}
