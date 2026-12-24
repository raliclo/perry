//! The integer clone of [`super::int_lane_loop`], read from the emitted IR of
//!
//! ```ts
//! function f(a: any, b: number) {
//!   let e = 7, d = 0;
//!   for (let c = 0; c < b; c++) { e ^= a.charCodeAt(c); d = 435 * e; e = 65535 & d; }
//!   return e;
//! }
//! ```

use perry_hir::types::Type;
use perry_hir::{BinaryOp, CompareOp, Expr, Function, Module, Param, Stmt, UpdateOp};

use crate::{compile_module, CompileOptions};

const A: u32 = 1;
const B: u32 = 2;
const C: u32 = 3;
const D: u32 = 4;
const E: u32 = 5;

fn param(id: u32, name: &str, ty: Type) -> Param {
    Param {
        byte_offset: 0,
        id,
        name: name.to_string(),
        ty,
        default: None,
        decorators: Vec::new(),
        is_rest: false,
        arguments_object: None,
    }
}

fn number(id: u32, name: &str, value: i64) -> Stmt {
    Stmt::Let {
        lexical: false,
        byte_offset: 0,
        id,
        name: name.to_string(),
        ty: Type::Number,
        mutable: true,
        init: Some(Expr::Integer(value)),
    }
}

fn set(id: u32, op: BinaryOp, left: Expr, right: Expr) -> Stmt {
    Stmt::Expr(Expr::LocalSet(
        id,
        Box::new(Expr::Binary {
            byte_offset: 0,
            op,
            left: Box::new(left),
            right: Box::new(right),
        }),
    ))
}

fn module_ir(on: bool) -> String {
    let code = Expr::Call {
        byte_end: 0,
        callee: Box::new(Expr::PropertyGet {
            object: Box::new(Expr::LocalGet(A)),
            property: "charCodeAt".to_string(),
            byte_offset: 0,
            byte_end: 0,
        }),
        args: vec![Expr::LocalGet(C)],
        type_args: Vec::new(),
        byte_offset: 0,
        callee_text: None,
    };
    let mut module = Module::new("int_lane_loop");
    module.init.push(Stmt::Expr(Expr::Call {
        byte_end: 0,
        callee: Box::new(Expr::FuncRef(1)),
        args: vec![Expr::String("abc".to_string()), Expr::Integer(3)],
        type_args: Vec::new(),
        byte_offset: 0,
        callee_text: None,
    }));
    module.functions.push(Function {
        byte_offset: 0,
        id: 1,
        name: "f".to_string(),
        type_params: Vec::new(),
        params: vec![param(A, "a", Type::Any), param(B, "b", Type::Number)],
        return_type: Type::Any,
        body: vec![
            number(E, "e", 7),
            number(D, "d", 0),
            Stmt::For {
                init: Some(Box::new(number(C, "c", 0))),
                condition: Some(Expr::Compare {
                    byte_offset: 0,
                    op: CompareOp::Lt,
                    left: Box::new(Expr::LocalGet(C)),
                    right: Box::new(Expr::LocalGet(B)),
                }),
                update: Some(Expr::Update {
                    id: C,
                    op: UpdateOp::Increment,
                    prefix: false,
                }),
                body: vec![
                    set(E, BinaryOp::BitXor, Expr::LocalGet(E), code),
                    set(D, BinaryOp::Mul, Expr::Integer(435), Expr::LocalGet(E)),
                    set(E, BinaryOp::BitAnd, Expr::Integer(65535), Expr::LocalGet(D)),
                ],
            },
            Stmt::Return(Some(Expr::LocalGet(E)), 0),
        ],
        is_async: false,
        is_generator: false,
        is_strict: true,
        is_exported: true,
        captures: Vec::new(),
        decorators: Vec::new(),
        was_plain_async: false,
        was_unrolled: false,
        construct_only: false,
    });
    let opts = CompileOptions {
        emit_ir_only: true,
        output_type: "executable".to_string(),
        disable_constfn_shapes: false,
        unloadable_image: false,
        ..Default::default()
    };
    super::int_lane_loop::TEST_ON.with(|t| t.set(on));
    let ir = compile_module(&module, opts).expect("module compiles");
    super::int_lane_loop::TEST_ON.with(|t| t.set(false));
    String::from_utf8(ir).expect("LLVM IR is UTF-8")
}

/// The blocks whose label starts with `for.int_lane.cond` or `.body`.
fn clone_blocks(ir: &str) -> String {
    let mut inside = false;
    let mut out = String::new();
    for line in ir.lines() {
        if !line.starts_with(' ') && line.contains(':') {
            inside = line.starts_with("for.int_lane.cond") || line.starts_with("for.int_lane.body");
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

#[test]
fn the_clone_is_integer_code_without_a_call() {
    let ir = module_ir(true);
    let clone = clone_blocks(&ir);
    assert!(clone.contains("mul i64"), "premise: the clone\n{ir}");
    for unwanted in [" call ", " double", "@"] {
        assert!(
            !clone.contains(unwanted),
            "the clone holds {unwanted:?}\n{clone}"
        );
    }
    // The ordinary loop is still there for every other value.
    assert!(ir.contains("for.int_lane.slow"), "{ir}");
    // Its read of an unproven receiver ends in the checked entry, or in the
    // body of that entry where the prototype was tested before.
    assert!(
        ["m", "b"]
            .iter()
            .any(|kind| ir.contains(&format!("call double @js_string_{kind}_charCodeAt1("))),
        "{ir}"
    );
}

#[test]
fn the_run_time_switch_is_asked_before_the_clone() {
    let ir = module_ir(true);
    let asked = ir.find("call i32 @perry_doe_bits").expect("the switch");
    assert!(asked < ir.find("\nfor.int_lane.entry").expect("the entry tests"));
    assert!(!module_ir(false).contains("for.int_lane"));
}
