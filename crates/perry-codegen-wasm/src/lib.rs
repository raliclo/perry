//! WebAssembly code generation backend for Perry
//!
//! Compiles HIR modules to WebAssembly binary format for `--target wasm`.
//! Produces a self-contained HTML file with embedded WASM (base64) and JS runtime bridge,
//! or the split layout: hashed runtime script, app script and module beside a page.
//!
//! All JSValues use NaN-boxing (f64) consistent with perry-runtime.
//! Runtime operations (strings, console, objects) are imported from JavaScript.

#![forbid(unsafe_code)]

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

/// Third-party files the page loads before the Perry program starts
/// (`--web-css`, `--web-script`, `--web-module`), each URL as written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageLibraries {
    pub styles: Vec<String>,
    pub scripts: Vec<String>,
    pub modules: Vec<ModuleLibrary>,
}

/// An ES module the boot imports; `global` names the `globalThis` property that
/// receives its namespace, or `None` to import it only for its side effects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleLibrary {
    pub global: Option<String>,
    pub url: String,
}

impl ModuleLibrary {
    /// Parses `--web-module [NAME=]URL`. The text before the first `=` is a global name
    /// only when it is a JavaScript identifier, so a URL holding `=` needs no prefix.
    pub fn parse(spec: &str) -> Self {
        if let Some((name, url)) = spec.split_once('=') {
            if is_js_identifier(name) && !url.is_empty() {
                return Self {
                    global: Some(name.to_string()),
                    url: url.to_string(),
                };
            }
        }
        Self {
            global: None,
            url: spec.to_string(),
        }
    }
}

fn is_js_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

impl PageLibraries {
    pub fn is_empty(&self) -> bool {
        self.styles.is_empty() && self.scripts.is_empty() && self.modules.is_empty()
    }

    /// `<link>` and classic `<script src>` tags. Classic scripts without `async`/`defer`
    /// run in document order, so these globals exist before Perry's scripts below them run.
    fn head_tags(&self) -> String {
        let mut tags = String::new();
        for url in &self.styles {
            tags.push_str(&format!(
                "\n  <link rel=\"stylesheet\" href=\"{}\">",
                html_escape(url)
            ));
        }
        for url in &self.scripts {
            tags.push_str(&format!(
                "\n  <script src=\"{}\"></script>",
                html_escape(url)
            ));
        }
        tags
    }

    /// A promise expression that settles once every module has been imported, in order,
    /// and its namespace stored, or `None` without modules. Module scripts are deferred
    /// past every classic script, so the boot awaits a dynamic `import()` instead; that
    /// form is also an external fetch under `script-src 'self'`, never inline code.
    fn modules_ready(&self) -> Option<String> {
        if self.modules.is_empty() {
            return None;
        }
        let list: Vec<String> = self
            .modules
            .iter()
            .map(|m| {
                let name = m.global.as_deref().map_or("null".to_string(), js_string);
                format!("[{name}, {}]", js_string(&m.url))
            })
            .collect();
        Some(format!(
            "(async () => {{\n  for (const [name, url] of [{}]) {{\n    const ns = await import(new URL(url, document.baseURI).href);\n    if (name !== null) globalThis[name] = ns;\n  }}\n}})()",
            list.join(", ")
        ))
    }
}

/// A double-quoted JavaScript string literal that is also safe inside an inline `<script>`.
fn js_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '<' => out.push_str("\\u003c"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Compile multiple HIR modules into a self-contained HTML file with embedded WASM.
pub fn compile_modules_to_wasm_html(
    modules: &[(String, Module)],
    title: &str,
    minify: bool,
) -> Result<String> {
    compile_modules_to_wasm_html_with(modules, title, minify, &PageLibraries::default())
}

/// `compile_modules_to_wasm_html`, loading `libs` before the program starts.
pub fn compile_modules_to_wasm_html_with(
    modules: &[(String, Module)],
    title: &str,
    minify: bool,
    libs: &PageLibraries,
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
{boot}.catch(e => {{
  document.getElementById("perry-root").textContent = "WASM Error: " + e.message;
  console.error("Boot error:", e);
}});
  </script>
</body>
</html>"#,
        head = page_head(title, &format!("{}{}", inline_styles(), libs.head_tags())),
        runtime_js = runtime_js,
        async_inject = async_inject,
        ffi_comment = ffi_comment,
        boot = match libs.modules_ready() {
            None => format!("bootPerryWasm(\"{wasm_b64}\")"),
            Some(ready) => format!("{ready}.then(() => bootPerryWasm(window.__perryWasmB64))"),
        },
        wasm_b64 = wasm_b64,
    );

    Ok(html)
}

/// Compile HIR modules into the split web layout: the shared stylesheet and runtime
/// script, the app script, the raw module and the page, each hashed file named for its
/// content. `stem` names the app's files; the files come back in that order, page last.
/// `libs` load before the program starts; the page references them and never inlines them.
pub fn compile_modules_to_wasm_split(
    modules: &[(String, Module)],
    title: &str,
    minify: bool,
    stem: &str,
    libs: &PageLibraries,
) -> Result<Vec<WebFile>> {
    let mut output = emit::compile_to_wasm_with_async(modules);
    let css = hashed_file(SPLIT_RUNTIME_STEM, "css", PAGE_CSS.as_bytes().to_vec());
    let runtime = hashed_file(
        SPLIT_RUNTIME_STEM,
        "js",
        split_runtime_js(minify).into_bytes(),
    );
    let wasm = hashed_file(stem, "wasm", std::mem::take(&mut output.wasm_bytes));

    let wasm_url = format!(
        "new URL(\"{}\", document.currentScript.src)",
        url_path_segment(&wasm.name)
    );
    // `document.currentScript` is null once the script yields, so the module's URL is
    // resolved before the libraries are awaited.
    let boot = match libs.modules_ready() {
        None => format!("bootPerryWasmFrom({wasm_url})"),
        Some(ready) => {
            format!("((wasm) => {ready}.then(() => bootPerryWasmFrom(wasm)))({wasm_url})")
        }
    };
    let app_js = format!(
        r#"{async_inject}{ffi_comment}
{boot}.catch(e => {{
  document.getElementById("perry-root").textContent = "WASM Error: " + e.message;
  console.error("Boot error:", e);
}});
"#,
        async_inject = async_impls_js(&output),
        ffi_comment = ffi_imports_note(
            &output,
            "a globalThis.__ffiImports set by a script that runs before this one"
        ),
    );
    let app = hashed_file(stem, "js", app_js.into_bytes());

    let html = format!(
        "{head}  <script src=\"{runtime}\"></script>\n  <script src=\"{app}\"></script>\n</body>\n</html>",
        head = page_head(
            title,
            &format!(
                "<link rel=\"stylesheet\" href=\"{}\">{}",
                html_escape(&url_path_segment(&css.name)),
                libs.head_tags()
            )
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
