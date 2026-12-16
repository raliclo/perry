use super::*;
use perry_hir::types::Type;

fn global(name: &str) -> Expr {
    Expr::ExternFuncRef {
        name: name.into(),
        param_types: vec![],
        return_type: Type::Any,
    }
}

/// The key the HIR hands `ObjectRest` for a computed pattern key (#15122).
fn to_property_key(key: Expr) -> Expr {
    Expr::Call {
        byte_end: 0,
        callee: Box::new(global("js_object_literal_to_property_key")),
        args: vec![key],
        type_args: vec![],
        byte_offset: 0,
        callee_text: None,
    }
}

fn run_js(expr: &Expr, prelude: &str, checks: &str) {
    let mut emitter = JsEmitter::new("object_rest", false);
    emitter.emit_expr(expr);
    let js = format!("{prelude}\nconst rest = {};\n{checks}", emitter.output);
    let result = std::process::Command::new("node")
        .arg("-e")
        .arg(&js)
        .output()
        .expect("Node is required for JS backend semantics tests");
    assert!(
        result.status.success(),
        "{}\n{js}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn computed_rest_keys_are_excluded_without_reading_them() {
    // `const { b, [k]: x, [s]: y, [n]: z, ...rest } = src`: the pattern already
    // read each excluded key, so the rest copy must not run their getters again.
    let expr = Expr::ObjectRest {
        object: Box::new(global("src")),
        exclude_keys: vec!["b".into()],
        computed_keys: vec![
            to_property_key(global("k")),
            to_property_key(global("s")),
            to_property_key(global("n")),
        ],
    };
    run_js(
        &expr,
        r#"
let reads = 0;
const k = "a", s = Symbol("s"), n = 0;
const src = {
  get a() { reads++; return 1; },
  get [s]() { reads++; return 2; },
  get 0() { reads++; return 3; },
  b: 4,
  c: 5,
  [Symbol.for("kept")]: 6,
};
Object.defineProperty(src, "hidden", { value: 7, enumerable: false });
"#,
        r#"
const assert = require("assert");
assert.strictEqual(reads, 0);
assert.deepStrictEqual(Reflect.ownKeys(rest), ["c", Symbol.for("kept")]);
assert.strictEqual(rest[Symbol.for("kept")], 6);
"#,
    );
}

/// Lower `source` with the real HIR lowering, emit it as JS and run it, so the
/// key helper reaches the emitter under the name the HIR really uses (#15122).
fn run_ts(source: &str) {
    let ast = perry_parser::parse_typescript(source, "object_rest.ts").unwrap();
    let module = perry_hir::lower::lower_module(&ast, "object_rest", "object_rest.ts").unwrap();
    let (js, _) = crate::compile_module_to_js(&module, false);
    // The declaration path also calls `requireObjectCoercible`, which this
    // backend leaves unbound too; it is outside this test.
    let js = format!(
        "const requireObjectCoercible = (v) => {{ if (v == null) throw new TypeError(); return v; }};\n{js}"
    );
    let result = std::process::Command::new("node")
        .arg("-e")
        .arg(&js)
        .output()
        .expect("Node is required for JS backend semantics tests");
    assert!(
        result.status.success(),
        "{}\n{js}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn lowered_computed_rest_keys_are_converted_once_and_excluded() {
    // The declaration, the assignment statement and an assignment whose key
    // suspends each lower the computed key through their own path; an
    // unhandled rejection from `suspending()` fails the Node run.
    run_ts(
        r#"
let reads = 0;
let keyCalls = 0;
function k(): string { keyCalls++; return "a"; }
function src(): any {
  const o: any = { b: 2, c: 3 };
  Object.defineProperty(o, "a", { get() { reads++; return 1; }, enumerable: true });
  return o;
}
function check(label: string, a: any, r: any): void {
  if (a !== 1 || reads !== 1 || keyCalls !== 1 || JSON.stringify(r) !== '{"b":2,"c":3}') {
    throw new Error(label + ": a=" + a + " reads=" + reads + " keyCalls=" + keyCalls + " rest=" + JSON.stringify(r));
  }
  reads = 0;
  keyCalls = 0;
}
const { [k()]: a1, ...r1 } = src();
check("declaration", a1, r1);
let a2: any;
let r2: any;
({ [k()]: a2, ...r2 } = src());
check("assignment statement", a2, r2);
async function suspending(): Promise<void> {
  let a3: any;
  let r3: any;
  ({ [await k()]: a3, ...r3 } = src());
  check("suspending assignment", a3, r3);
}
suspending();
"#,
    );
}

/// `const before = 1; const o = <src>; const r = <rest of o without keys>;`,
/// the shape `pattern_binding.rs` lowers `const { a, ...r } = o` to (#16355).
fn static_rest_module(keys: &[&str]) -> String {
    use perry_hir::ir::{Module, Stmt};
    let let_ = |id, name: &str, init| Stmt::Let {
        id,
        name: name.into(),
        ty: Type::Any,
        mutable: false,
        init: Some(init),
        byte_offset: 0,
        lexical: true,
    };
    let mut m = Module::new("object_rest");
    m.init.push(let_(1, "before", Expr::Number(1.0)));
    m.init.push(let_(2, "o", global("makeSource")));
    m.init.push(let_(
        3,
        "r",
        Expr::ObjectRest {
            object: Box::new(Expr::LocalGet(2)),
            exclude_keys: keys.iter().map(|k| k.to_string()).collect(),
            computed_keys: vec![],
        },
    ));
    crate::compile_module_to_js(&m, false).0
}

/// `node --check` the module on its own, then run it after `prelude` and
/// before `checks`.
fn check_and_run_module(js: &str, prelude: &str, checks: &str) {
    let dir = std::env::temp_dir().join(format!("perry-object-rest-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let module_path = dir.join("module.js");
    std::fs::write(&module_path, js).unwrap();
    let check = std::process::Command::new("node")
        .arg("--check")
        .arg(&module_path)
        .output()
        .expect("Node is required for JS backend semantics tests");
    assert!(
        check.status.success(),
        "node --check: {}\n{js}",
        String::from_utf8_lossy(&check.stderr)
    );
    let program = format!("{prelude}\n{js}\n{checks}");
    let result = std::process::Command::new("node")
        .arg("-e")
        .arg(&program)
        .output()
        .expect("Node is required for JS backend semantics tests");
    assert!(
        result.status.success(),
        "{}\n{program}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn static_rest_keys_keep_the_module_and_emit_valid_js() {
    // One key, two keys (one binding each), a non-identifier key, and no key.
    let prelude = r#"
let reads = 0;
const makeSource = {
  get a() { reads++; return 1; },
  b: 2,
  "a-b": 3,
  c: 4,
  [Symbol.for("kept")]: 5,
};
Object.defineProperty(makeSource, "hidden", { value: 6, enumerable: false });
"#;
    let cases: [(&[&str], &str); 4] = [
        (&["a"], r#"["b", "a-b", "c", Symbol.for("kept")]"#),
        (&["a", "b"], r#"["a-b", "c", Symbol.for("kept")]"#),
        (&["a-b"], r#"["a", "b", "c", Symbol.for("kept")]"#),
        (&[], r#"["a", "b", "a-b", "c", Symbol.for("kept")]"#),
    ];
    for (keys, expected) in cases {
        let js = static_rest_module(keys);
        // The getter runs only when `a` is copied into the rest object.
        let reads = if keys.contains(&"a") { 0 } else { 1 };
        check_and_run_module(
            &js,
            prelude,
            &format!(
                r#"
const assert = require("assert");
assert.strictEqual(before, 1);
assert.strictEqual(o, makeSource);
assert.deepStrictEqual(Reflect.ownKeys(r), {expected});
assert.strictEqual(reads, {reads});
"#
            ),
        );
    }
}

#[test]
fn lowered_static_rest_keys_run_like_node() {
    // Two static keys and a string-literal key that is not an identifier, through
    // the real lowering.
    run_ts(
        r#"
const o: any = { a: 1, b: 2, "a-b": 3, c: 5 };
const { a, b, "a-b": q, ...r } = o;
if (a !== 1 || b !== 2 || q !== 3 || JSON.stringify(r) !== '{"c":5}') {
  throw new Error("a=" + a + " b=" + b + " q=" + q + " rest=" + JSON.stringify(r));
}
const { ...all } = o;
if (JSON.stringify(all) !== '{"a":1,"b":2,"a-b":3,"c":5}') {
  throw new Error("all=" + JSON.stringify(all));
}
"#,
    );
}
