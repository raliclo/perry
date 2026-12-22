//! #12640: a census fact turns off only the families whose objects it can
//! reach. Checked proofs are off (an ILP32 target), so the census alone
//! decides whether `const o = Object.create(p)` births its keys.
use super::*;

/// The layouts `src`'s module would birth, under the census of `src`.
fn candidate_keys(src: &str) -> Vec<Vec<String>> {
    let src = src.to_string();
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(move || {
            let mut cache = perry_diagnostics::SourceCache::new();
            let parsed = perry_parser::parse_typescript_with_cache(&src, "cf.ts", &mut cache)
                .expect("parses");
            let mut census = perry_hir::ProtoCensus::default();
            perry_hir::scan_proto_census(&parsed.module, &mut census);
            let hir = perry_hir::lower_module(&parsed.module, "cf", "cf.ts").expect("lowers");
            crate::proto_constants::with_test_census(census, || {
                collect(&hir, "cf", "i686-unknown-linux-gnu");
                let keys = MODULE_CREATE_FAMILIES.with(|m| {
                    m.borrow()
                        .candidates
                        .values()
                        .map(|s| s.keys.clone())
                        .collect()
                });
                clear();
                keys
            })
        })
        .expect("spawn")
        .join()
        .expect("lowering thread")
}

fn births_v(src: &str) -> bool {
    candidate_keys(src)
        .iter()
        .any(|keys| keys.iter().any(|k| k == "v"))
}

const FAMILY: &str = "const o = Object.create(p);\no.v = 1;\no.w = 2;\nconsole.log(o.v, o.w);\n";

#[test]
fn an_unrelated_freeze_define_or_relink_leaves_the_family_on() {
    let base = format!("const p = {{ a: 1 }};\n{FAMILY}");
    assert!(births_v(&base), "the witness family is live");
    for fact in [
        "Object.freeze(q);",
        "Object.seal(q);",
        "Reflect.preventExtensions(q);",
        "Object.defineProperty(q, 'v', { set(x) {} });",
        "Object.defineProperty(q, k, d);",
        "Object.setPrototypeOf(q, null);",
        "Object.freeze({ v: 1 });",
    ] {
        let src = format!("const p = {{ a: 1 }};\nconst q = {{ b: 2 }};\nlet k = 'v'; let d = {{}};\n{fact}\n{FAMILY}");
        assert!(
            births_v(&src),
            "{fact}: an unrelated target turned the family off"
        );
    }
}

#[test]
fn a_fact_on_the_family_or_an_unresolved_target_turns_it_off() {
    for fact in [
        "Object.freeze(p);",
        "Object.defineProperty(p, 'v', { set(x) {} });",
        "Object.defineProperty(p, k, d);",
        "Object.setPrototypeOf(p, q);",
        "Object.defineProperty(o, 'v', { set(x) {} });",
        "Object.preventExtensions(o);",
        // Not resolvable to one binding: every family stays off.
        "function f(x: any) { Object.freeze(x); }\nf(q);",
        "function g(p: any) { Object.freeze(p); }",
        "const r = q;\nObject.freeze(r);",
        "const fr = Object.freeze;",
    ] {
        let (before, after) = if fact.contains("(o") {
            ("", fact)
        } else {
            (fact, "")
        };
        let family = FAMILY.replacen("o.v = 1;", &format!("{after}\no.v = 1;"), 1);
        let src = format!(
            "const p = {{ a: 1 }};\nconst q = {{ b: 2 }};\nlet k = 'v'; let d = {{}};\n{before}\n{family}"
        );
        assert!(!births_v(&src), "{fact}: the family must be off");
    }
}
