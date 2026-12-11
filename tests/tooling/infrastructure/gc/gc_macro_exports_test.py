#!/usr/bin/env python3
"""Regression coverage for #10389 through the runtime symbol scanner itself."""
import tempfile
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[4] / 'scripts'))

from gc_root_dominance_check import (codegen_birth_bodies, runtime_symbols,
                                      macro_generated_symbols)


def main():
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "exports.rs"
        source.write_text('''macro_rules! regex_value {
    ($name:ident, $all:expr) => {
        #[no_mangle] pub extern "C" fn $name() {}
    };
}
regex_value!(js_string_replace_regex_fn, false);
regex_value!(js_string_replace_all_regex_fn, true);
wasm_export_call_shim!(js_wasm_export_call_0);
two_operand_value_entry!(
    /// An attributed multiline invocation.
    js_path_basename_ext_value => super::js_path_basename_ext, f64, KEEP);
pub extern "C-unwind" fn js_literal_unwind() {}
fn body() {
    assert_eq!(js_decoy, 0);
}
''')
        expected = {"js_string_replace_regex_fn", "js_string_replace_all_regex_fn",
                    "js_wasm_export_call_0", "js_path_basename_ext_value"}
        assert macro_generated_symbols((tmp,)) == expected
        assert runtime_symbols((tmp,)) == expected | {"js_literal_unwind"}
        # Removing a macro call removes its symbol; a hard-coded set of names
        # would not pass this control.
        source.write_text(source.read_text().replace(
            "regex_value!(js_string_replace_regex_fn, false);", ""))
        assert "js_string_replace_regex_fn" not in runtime_symbols((tmp,))
    print("GC macro export regression: inline, multiline and unwind symbols visible; indented assertions excluded")


def counted_entries():
    """`js_name = <count>` entries name their exports (concat_parts_fixed_entry!)."""
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "fixed.rs").write_text('''macro_rules! fixed_entry {
    ($($name:ident = $n:literal),* $(,)?) => {$(
        #[unsafe(no_mangle)]
        pub extern "C" fn $name() {}
    )*};
}

fixed_entry! {
    js_fixed_2 = 2,
    js_fixed_3 = 3,
}
''')
        assert macro_generated_symbols((tmp,)) == {"js_fixed_2", "js_fixed_3"}
    print("GC macro export regression: counted macro entries visible")


def parameter_published_births():
    """A birth published through a `helper: &str` parameter has a body."""
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "shared.rs"
        source.write_text('''const DIRECT: &str = "perry_birth_direct";
const EMPTY: &str = "perry_birth_empty";
const SIZED: &str = "perry_birth_sized";
fn direct(ctx: &mut FnCtx<'_>) {
    publish(ctx, DIRECT, vec![], format!(r#"
  call ptr @js_inline_arena_slow_alloc()
"#));
}
pub(crate) fn empty_array(ctx: &mut FnCtx<'_>, n: u64) -> String {
    match n {
        0 => with(ctx, EMPTY, 0),
        n => with(ctx, SIZED, n),
    }
}
fn sized_body() -> String {
    format!(r#"
  %sized = call ptr @js_inline_arena_slow_alloc()
"#)
}
fn with(ctx: &mut FnCtx<'_>, helper: &str, slots: u64) -> String {
    let body = if helper == SIZED { sized_body() } else { format!(r#"
  %empty = call ptr @js_inline_arena_slow_alloc()
"#) };
    publish(ctx, helper, params, body);
}
''')
        bodies = codegen_birth_bodies(tmp)
        assert set(bodies) == {"perry_birth_direct", "perry_birth_empty",
                               "perry_birth_sized"}, sorted(bodies)
        assert "%sized" in bodies["perry_birth_sized"]
        # A helper that is no longer published loses its body.
        source.write_text(source.read_text().replace(
            "publish(ctx, helper, params, body);", ""))
        assert set(codegen_birth_bodies(tmp)) == {"perry_birth_direct"}
    print("GC birth bodies: parameter-published helpers visible")


if __name__ == "__main__":
    main()
    counted_entries()
    parameter_published_births()
