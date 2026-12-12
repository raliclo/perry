//! An async method's step closure captures the method's receiver in its
//! reserved `this` slot (`CAPTURES_THIS_FLAG`). That receiver is lexical (the
//! async call's own `this`): no call path rewrites the slot, so an explicit
//! receiver handed to the step (a native host job entering it through
//! `perry_host_function_rebind_this_v1` with the plain call receiver
//! `undefined`) leaves it in place. An object-literal method captures no
//! `this` at all: it binds the receiver of each activation (#12209).
//!
//! An IR census of the capture words the closure births carry.

use perry_codegen::{compile_module, CompileOptions};

const CAPTURES_THIS: u64 = 0x8000_0000;

fn ir_of(source: &str) -> String {
    let ast = perry_parser::parse_typescript(source, "async_this.ts").unwrap();
    let mut hir = perry_hir::lower_module(&ast, "async_this", "async_this.ts").unwrap();
    perry_transform::lower_async_module_body(&mut hir);
    perry_transform::transform_async_to_generator(&mut hir);
    perry_transform::transform_generators_without_private_frames(&mut hir);
    let options = CompileOptions {
        is_entry_module: true,
        emit_ir_only: true,
        ..Default::default()
    };
    String::from_utf8(compile_module(&hir, options).unwrap()).unwrap()
}

/// The low 32-bit capture words of every closure birth in `ir` that captures
/// `this`: the `i32` count a `js_closure_alloc*` call takes, or the low word OR-ed
/// into a birth header.
fn this_capturing_words(ir: &str) -> Vec<u64> {
    let mut words = Vec::new();
    for line in ir.lines() {
        let birth = line.contains("@js_closure_alloc") || line.contains(" = or i64 ");
        if !birth {
            continue;
        }
        for token in line.split(|c: char| !c.is_ascii_digit() && c != '-') {
            let Ok(value) = token.parse::<i64>() else {
                continue;
            };
            let word = (value as u64) & 0xFFFF_FFFF;
            if word & CAPTURES_THIS != 0 && word & 0x3FFF_FFFF != 0 && word & 0x3FFF_FFFF < 0x1000 {
                words.push(word);
            }
        }
    }
    words
}

#[test]
fn async_method_step_closure_keeps_its_receiver() {
    let ir = ir_of(
        r#"
class FileService {
  n = 7;
  throwIfReadonly(p: any, r: any) { return p; }
  async withWriteProvider(r: any) { return { tag: "p" + r + this.n }; }
  async writeFile(r: any, c: any, options?: any) {
    const provider = this.throwIfReadonly(await this.withWriteProvider(r), r);
    return provider.tag + c;
  }
}
new FileService().writeFile("x", "y").then((v: any) => console.log(v));
const viaCall = async function (this: any) { await 0; return this.n; };
viaCall.call({ n: 1 }).then((v: any) => console.log(v));
"#,
    );
    let words = this_capturing_words(&ir);
    assert!(
        !words.is_empty(),
        "the async methods' step closures capture `this`:\n{ir}"
    );
}

#[test]
fn an_object_literal_method_captures_no_this() {
    // The method binds the receiver of each activation; only the arrow it
    // returns captures `this`, lexically, from that activation.
    let ir = ir_of(
        r#"
const o: any = { n: 1, m() { return () => this.n; } };
const other: any = { n: 2 };
console.log(o.m.call(other)());
"#,
    );
    let words = this_capturing_words(&ir);
    assert_eq!(
        words.len(),
        1,
        "only the arrow captures `this`, not the method: {words:x?}\n{ir}"
    );
}
