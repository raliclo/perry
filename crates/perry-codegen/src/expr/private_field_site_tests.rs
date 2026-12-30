//! A compiled `this.#x` site's word hit sends a hole slot to the miss before
//! it reads or overwrites it: a class family's optional private field is
//! absent until its definition fills the slot.

fn compile(source: &str) -> String {
    let ast = perry_parser::parse_typescript(source, "pfield_site.ts").unwrap();
    let m = perry_hir::lower_module(&ast, "pfield_site", "pfield_site.ts").unwrap();
    String::from_utf8(
        crate::compile_module(
            &m,
            crate::CompileOptions {
                emit_ir_only: true,
                ..Default::default()
            },
        )
        .unwrap(),
    )
    .unwrap()
}

/// The body of the defined function whose name contains `needle`.
fn function(ir: &str, needle: &str) -> String {
    ir.lines()
        .skip_while(|l| !(l.starts_with("define ") && l.contains(needle)))
        .take_while(|l| *l != "}")
        .collect::<Vec<_>>()
        .join("\n")
}

/// The block labelled `label` (up to its next blank line).
fn block<'a>(body: &'a str, label: &str) -> &'a str {
    let start = body
        .find(&format!("\n{label}:"))
        .unwrap_or_else(|| panic!("no block {label}"))
        + 1;
    let rest = &body[start..];
    &rest[..rest.find("\n\n").unwrap_or(rest.len())]
}

/// The label of each `pfield.hit.*` (site word) block of `body`.
fn word_hits(body: &str) -> Vec<String> {
    body.lines()
        .filter_map(|l| l.strip_suffix(':'))
        .filter(|l| l.starts_with("pfield.hit."))
        .map(str::to_string)
        .collect()
}

const SOURCE: &str = r#"
class Box {
  #v = 1;
  get() { return this.#v; }
  set(x: number) { this.#v = x; }
}
const b = new Box();
b.set(2);
console.log(b.get());
"#;

#[test]
fn a_word_hit_sends_a_hole_slot_to_the_miss() {
    let ir = compile(SOURCE);
    for (method, op) in [("Box__get", "read"), ("Box__set", "write")] {
        let body = function(&ir, method);
        let hits = word_hits(&body);
        assert!(!hits.is_empty(), "{op}: the site has a word hit");
        for hit in hits {
            let hit_block = block(&body, &hit);
            let hole = hit_block
                .lines()
                .find(|l| l.contains("icmp eq i64") && l.contains(crate::nanbox::TAG_HOLE_I64))
                .unwrap_or_else(|| panic!("{op}: {hit} tests the slot for the hole:\n{hit_block}"));
            let is_hole = hole.trim_start().split(' ').next().unwrap();
            assert!(
                hit_block.lines().any(|l| {
                    let l = l.trim_start();
                    l.starts_with(&format!("br i1 {is_hole}, label %"))
                        && l.contains(", label %pfield.present")
                }),
                "{op}: a hole slot takes the other arm, the miss:\n{hit_block}"
            );
        }
    }
}

/// A class with a private method, a scalar and a pointer-carrying private
/// field, born on its family layout: the census probe of stem `pclaim`.
pub(super) fn family_ir() -> String {
    super::field_hole_tests::compile(
        r#"
        class P {
          #n = 1;
          #list: any = [];
          #push(v: any) { this.#list.push(v); return this.#n; }
          add(v: any) { return this.#push(v); }
        }
        function mk(v: any) { const o = new P(); o.add(v); return o; }
        const keep: any[] = [];
        for (let i = 0; i < 3; i++) keep.push(mk(i));
        console.log(keep.length, keep[1].add({}));
        "#,
        "private_family",
    )
}

/// `new P()` defines the brand and each field by one store behind the layout
/// word and the hole; the runtime's definition is the other arm of each.
#[test]
fn a_family_birth_fills_its_private_elements_in_place() {
    let ir = family_ir();
    let maker = function(&ir, "__mk");
    let fills = |label: &str| {
        maker
            .lines()
            .filter(|l| l.starts_with(label) && l.ends_with(':'))
            .count()
    };
    assert_eq!(
        fills("pclaim.fill."),
        3,
        "the brand and two fields:\n{maker}"
    );
    assert_eq!(fills("pclaim.runtime."), 3);
    for claim in ["js_private_brand_add(", "js_private_field_add("] {
        for call in maker.lines().filter(|l| l.contains(claim)) {
            let at = maker.find(call).unwrap();
            let label = maker[..at]
                .lines()
                .rev()
                .find(|l| l.ends_with(':'))
                .unwrap();
            assert!(label.starts_with("pclaim.runtime."), "{label} {call}");
        }
    }
}

/// `this.#m()` of a family class tests the layout word and the brand's slot;
/// a hole there is no brand, and only the runtime guard says so.
#[test]
fn a_family_method_guard_tests_the_brand_slot() {
    let ir = family_ir();
    let body = function(&ir, "P__add(");
    let slot = body
        .lines()
        .find(|l| l.starts_with("pfamily.slot.") && l.ends_with(':'))
        .unwrap_or_else(|| panic!("no family guard:\n{body}"));
    let test = block(&body, slot.trim_end_matches(':'));
    assert!(test.contains(crate::nanbox::TAG_HOLE_I64), "{test}");
    let last = test.lines().last().unwrap();
    assert!(
        last.starts_with("  br i1 ") && last.contains(", label %pfamily.hit."),
        "{test}"
    );
    assert!(body.contains("call double @js_private_method_guard("));
}

/// The address of a private slot comes from the biased receiver, as on every other
/// receiver route, so that no access waits for the value of the one before.
#[test]
fn a_family_access_masks_no_receiver() {
    let ir = super::field_hole_tests::compile(
        r#"
        class P { #n = 0; bump(x: number) { this.#n = this.#n + x; return this.#n; } }
        const p = new P();
        for (let i = 0; i < 9; i++) p.bump(i);
        console.log(p.bump(1));
        "#,
        "private_family_address",
    );
    let body = function(&ir, "P__bump(");
    assert!(body.contains("pfield.hit_family"), "{body}");
    let mask = crate::nanbox::POINTER_MASK_I64;
    assert!(
        !body
            .lines()
            .any(|l| l.contains(" = and i64 ") && l.ends_with(mask)),
        "{body}"
    );
}
