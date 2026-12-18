//! #17232: the int32 shadow slot is seeded at entry.

use std::sync::Arc;

use crate::codegen::{ElisionFacts, ProgramFactsView};
use crate::{compile_module, CompileOptions};
use perry_hir::Module;

const SRC: &str = "export function sh(a: Float64Array) {\n\
                   const v = a[0];\n\
                   return (v & 7) + (v | 0);\n\
                   }\n";

fn lower(src: &str) -> Module {
    let src = src.to_string();
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(move || {
            let mut cache = perry_diagnostics::SourceCache::new();
            let parsed = perry_parser::parse_typescript_with_cache(&src, "iss.ts", &mut cache)
                .expect("parses");
            perry_hir::lower_module(&parsed.module, "iss", "iss.ts").expect("lowers")
        })
        .expect("spawn")
        .join()
        .expect("lowering thread")
}

fn let_id(m: &Module, name: &str) -> u32 {
    let text = format!("{m:?}");
    let mut rest = text.as_str();
    while let Some(i) = rest.find("Let { id: ") {
        rest = &rest[i + 10..];
        let num: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        let j = rest.find("name: \"").expect("named let");
        if rest[j + 7..].starts_with(&format!("{name}\"")) {
            return num.parse().expect("id");
        }
    }
    panic!("no let {name}");
}

fn ir() -> String {
    let m = lower(SRC);
    let mut elision = ElisionFacts::default();
    elision.undef_number_inputs.insert(let_id(&m, "v"));
    let opts = CompileOptions {
        emit_ir_only: true,
        program_facts: ProgramFactsView {
            elision: Arc::new(elision),
            ..Default::default()
        },
        ..Default::default()
    };
    String::from_utf8(compile_module(&m, opts).expect("compiles")).expect("UTF-8")
}

fn bodies(ir: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur: Option<Vec<&str>> = None;
    for l in ir.lines() {
        if l.starts_with("define")
            && (l.contains("@perry_fn_iss__sh(") || l.contains("@perry_fn_iss__sh$"))
        {
            cur = Some(Vec::new());
        }
        if let Some(body) = cur.as_mut() {
            body.push(l);
            if l == "}" {
                out.push(cur.take().unwrap().join("\n"));
            }
        }
    }
    assert!(!out.is_empty(), "sh bodies defined:\n{ir}");
    out
}

/// The `alloca i32` slots of `body` that are stored a computed word and
/// loaded back: the shadow.
fn shadow_slots(body: &str) -> Vec<String> {
    body.lines()
        .filter_map(|l| {
            let (dst, rest) = l.trim().split_once(" = ")?;
            rest.starts_with("alloca i32").then(|| dst.to_string())
        })
        .filter(|slot| {
            let stored = body.lines().any(|l| {
                l.trim().starts_with("store i32 %")
                    && l.trim_end().ends_with(&format!("ptr {slot}"))
            });
            let loaded = body
                .lines()
                .any(|l| l.contains(&format!("load i32, ptr {slot}")));
            stored && loaded
        })
        .collect()
}

#[test]
fn the_int32_shadow_is_seeded_with_zero_at_entry() {
    let ir = ir();
    for body in bodies(&ir) {
        let slots = shadow_slots(&body);
        assert!(!slots.is_empty(), "`v` has an int32 shadow:\n{body}");
        for slot in slots {
            let seed = format!("store i32 0, ptr {slot}");
            let seed_at = body.lines().position(|l| l.trim() == seed);
            let first_word = body.lines().position(|l| {
                l.trim().starts_with("store i32 %")
                    && l.trim_end().ends_with(&format!("ptr {slot}"))
            });
            assert!(
                matches!((seed_at, first_word), (Some(s), Some(w)) if s < w),
                "{slot} is seeded with 0 before the binding stores its word:\n{body}"
            );
        }
    }
}
