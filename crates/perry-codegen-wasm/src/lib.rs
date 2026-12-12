//! WebAssembly code generation backend for Perry
//!
//! Compiles HIR modules to WebAssembly binary format for `--target wasm`.
//! Produces a self-contained HTML file with embedded WASM (base64) and JS runtime bridge,
//! or the split layout: hashed runtime script, app script and module beside a page.
//!
//! All JSValues use NaN-boxing (f64) consistent with perry-runtime.
//! Runtime operations (strings, console, objects) are imported from JavaScript.

pub mod emit;

use anyhow::Result;
use perry_base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use perry_hir::ir::Module;
use sha2::{Digest, Sha256};

/// DOM widgets shared with the web-runtime loader, without legacy value or state handling.
pub const UI_DOM_JS: &str = include_str!("../../perry/src/commands/compile/run_pipeline/ui_dom.js");

// Keep the legacy script's initialization order and bytes, including before minification.
static WASM_RUNTIME_JS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    const MARKER: &str = "// @dom ";
    let mut sections = UI_DOM_JS.split(MARKER).skip(1);
    let mut runtime = include_str!("wasm_runtime.js").split(MARKER);
    let mut js = runtime.next().unwrap().to_owned();
    for slot in runtime {
        let (name, rest) = slot.split_once('\n').unwrap();
        let section = sections.next().expect("missing ui_dom.js section");
        let (key, body) = section.split_once('\n').unwrap();
        assert_eq!(name, key, "mismatched ui_dom.js section");
        js.push_str(body);
        js.push_str(rest);
    }
    assert!(sections.next().is_none(), "unused ui_dom.js section");
    js
});

/// `bootPerryWasmFrom`, appended to the runtime only in the split layout so the
/// single-file page keeps its exact bytes.
const WASM_BOOT_SPLIT_JS: &str = include_str!("wasm_boot_split.js");

/// Name of the shared runtime script in the split layout, before its hash.
pub const SPLIT_RUNTIME_STEM: &str = "perry-runtime";

/// One file of the split web layout: its name in the output directory and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Compile multiple HIR modules into a self-contained HTML file with embedded WASM.
pub fn compile_modules_to_wasm_html(
    modules: &[(String, Module)],
    title: &str,
    minify: bool,
) -> Result<String> {
    let output = emit::compile_to_wasm_with_async(modules);
    let wasm_b64 = BASE64.encode(&output.wasm_bytes);

    let runtime_js = if minify {
        perry_codegen_js::minify::minify_js(&WASM_RUNTIME_JS)
    } else {
        WASM_RUNTIME_JS.to_string()
    };

    let async_inject = async_impls_js(&output);
    let ffi_comment = ffi_imports_note(&output, "__ffiImports or bootPerryWasm 2nd arg");

    let html = format!(
        r#"{head}  <script>
{runtime_js}{async_inject}{ffi_comment}
  </script>
  <script>
window.__perryWasmB64 = "{wasm_b64}";
bootPerryWasm("{wasm_b64}").catch(e => {{
  document.getElementById("perry-root").textContent = "WASM Error: " + e.message;
  console.error("Boot error:", e);
}});
  </script>
</body>
</html>"#,
        head = page_head(title, &inline_styles()),
        runtime_js = runtime_js,
        async_inject = async_inject,
        ffi_comment = ffi_comment,
        wasm_b64 = wasm_b64,
    );

    Ok(html)
}

/// Compile HIR modules into the split web layout: the shared stylesheet and runtime
/// script, the app script, the raw module and the page, each hashed file named for its
/// content. `stem` names the app's files; the files come back in that order, page last.
pub fn compile_modules_to_wasm_split(
    modules: &[(String, Module)],
    title: &str,
    minify: bool,
    stem: &str,
) -> Result<Vec<WebFile>> {
    let mut output = emit::compile_to_wasm_with_async(modules);
    let css = hashed_file(SPLIT_RUNTIME_STEM, "css", PAGE_CSS.as_bytes().to_vec());
    let runtime = hashed_file(
        SPLIT_RUNTIME_STEM,
        "js",
        split_runtime_js(minify).into_bytes(),
    );
    let wasm = hashed_file(stem, "wasm", std::mem::take(&mut output.wasm_bytes));

    let app_js = format!(
        r#"{async_inject}{ffi_comment}
bootPerryWasmFrom(new URL("{wasm_url}", document.currentScript.src)).catch(e => {{
  document.getElementById("perry-root").textContent = "WASM Error: " + e.message;
  console.error("Boot error:", e);
}});
"#,
        async_inject = async_impls_js(&output),
        ffi_comment = ffi_imports_note(
            &output,
            "a globalThis.__ffiImports set by a script that runs before this one"
        ),
        wasm_url = url_path_segment(&wasm.name),
    );
    let app = hashed_file(stem, "js", app_js.into_bytes());

    let html = format!(
        "{head}  <script src=\"{runtime}\"></script>\n  <script src=\"{app}\"></script>\n</body>\n</html>",
        head = page_head(
            title,
            &format!("<link rel=\"stylesheet\" href=\"{}\">", html_escape(&url_path_segment(&css.name)))
        ),
        runtime = html_escape(&url_path_segment(&runtime.name)),
        app = html_escape(&url_path_segment(&app.name)),
    );
    let page = WebFile {
        name: format!("{stem}.html"),
        bytes: html.into_bytes(),
    };
    Ok(vec![css, runtime, app, wasm, page])
}

fn split_runtime_js(minify: bool) -> String {
    let runtime = WASM_RUNTIME_JS.replacen(RESET_STYLE_INSERT, RESET_STYLE_ADOPT, 1);
    let js = format!("{runtime}{WASM_BOOT_SPLIT_JS}");
    if minify {
        perry_codegen_js::minify::minify_js(&js)
    } else {
        js
    }
}

/// The page's own rules, inline in the single-file page and the shared stylesheet in the split one.
const PAGE_CSS: &str = "    * { margin: 0; padding: 0; box-sizing: border-box; }
    html, body { width: 100vw; height: 100vh; overflow: hidden; }
    #perry-root { width: 100%; flex: 1 1 0%; min-height: 0; display: flex; flex-direction: column; overflow: hidden; }
";

/// The runtime's CSS reset goes in through this line. The split runtime adopts the sheet
/// instead, because a strict CSP (`style-src` without `'unsafe-inline'`) refuses `<style>`.
const RESET_STYLE_INSERT: &str = "  document.head.appendChild(s);\n})();";
const RESET_STYLE_ADOPT: &str = "  __perryAdoptStyle(s);\n})();";

fn page_head(title: &str, styles: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html>
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title}</title>
  {styles}
</head>
<body>
  <div id="perry-root"></div>
"#,
        title = html_escape(title),
    )
}

fn inline_styles() -> String {
    format!("<style>\n{PAGE_CSS}  </style>")
}

fn async_impls_js(output: &emit::WasmCompileOutput) -> String {
    if output.async_js.is_empty() {
        String::new()
    } else {
        format!("\n// === Generated async function implementations ===\nconst __asyncFuncImpls = {{\n{}\n}};\n", output.async_js)
    }
}

fn ffi_imports_note(output: &emit::WasmCompileOutput, how: &str) -> String {
    if output.ffi_imports.is_empty() {
        String::new()
    } else {
        format!(
            "\n// === FFI imports required (provide via {how}) ===\n// {}\n",
            output.ffi_imports.join(", ")
        )
    }
}

/// `<stem>.<first 12 hex digits of the SHA-256 of bytes>.<ext>`
fn hashed_file(stem: &str, ext: &str, bytes: Vec<u8>) -> WebFile {
    let digest = Sha256::digest(&bytes);
    let hash: String = digest[..6].iter().map(|b| format!("{b:02x}")).collect();
    WebFile {
        name: format!("{stem}.{hash}.{ext}"),
        bytes,
    }
}

fn url_path_segment(name: &str) -> String {
    name.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'.' | b'-' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Get the list of FFI function names that a WASM module requires as imports.
pub fn get_ffi_imports(modules: &[(String, Module)]) -> Vec<String> {
    let output = emit::compile_to_wasm_with_async(modules);
    output.ffi_imports
}

/// Get the raw WASM binary (for non-HTML output)
pub fn compile_modules_to_wasm(modules: &[(String, Module)]) -> Result<Vec<u8>> {
    Ok(emit::compile_to_wasm(modules))
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::WASM_RUNTIME_JS;

    #[test]
    fn text_input_callbacks_pass_plain_js_strings_to_wasm_closures() {
        assert_eq!(
            WASM_RUNTIME_JS
                .matches("callWasmClosure(el._perryCallback, el.value)")
                .count(),
            4,
            "TextField, SecureField, TextArea, and DatePicker must pass their DOM strings directly"
        );
        assert!(
            !WASM_RUNTIME_JS
                .lines()
                .any(|line| { line.contains("callWasmClosure") && line.contains("fromJsValue") }),
            "callWasmClosure owns JS-value conversion; callers must not pre-box arguments"
        );
    }
}

#[cfg(test)]
mod max_width_tests {
    use super::*;
    use perry_hir::{Expr, Stmt};

    #[test]
    fn max_width_uses_the_runtime_bridge() {
        let mut module = Module::new("max_width");
        module.init.push(Stmt::Expr(Expr::NativeMethodCall {
            byte_offset: 0,
            module: "perry/ui".into(),
            class_name: None,
            object: None,
            method: "widgetSetMaxWidth".into(),
            args: vec![Expr::Number(1.0), Expr::Number(640.0)],
        }));
        let modules = vec![("max_width".into(), module)];
        let wasm = compile_modules_to_wasm(&modules).unwrap();
        // UI calls use the generic bridge with the mapped runtime name in the
        // data section (the separate FFI import list is for declare functions).
        let symbol = b"perry_ui_widget_set_max_width";
        assert!(wasm.windows(symbol.len()).any(|bytes| bytes == symbol));
    }
}

#[cfg(test)]
mod scoped_temp_tests;

#[cfg(test)]
mod split_layout_tests;
