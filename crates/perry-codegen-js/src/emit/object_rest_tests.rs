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
