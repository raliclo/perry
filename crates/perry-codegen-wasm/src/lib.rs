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
/// (`--web-css`, `--web-script`, `--web-module`), each URL as written; a stylesheet
/// may also be a local file (`PageStyle`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageLibraries {
    pub styles: Vec<PageStyle>,
    pub scripts: Vec<String>,
    pub modules: Vec<ModuleLibrary>,
}

/// A `--web-css` stylesheet: a URL the page links as written, or a local file, which the
/// split layout writes beside the page under a hashed name and the single-file page inlines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageStyle {
    Url(String),
    File { stem: String, bytes: Vec<u8> },
}

impl PageStyle {
    /// Reads `--web-css VALUE`: a remote URL stays a link; a value naming a local file is
    /// that file. Anything else is linked as written, relative to the page.
    pub fn from_arg(value: &str) -> std::io::Result<Self> {
        let path = std::path::Path::new(value);
        if is_remote_url(value) || !path.is_file() {
            return Ok(Self::Url(value.to_string()));
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("style");
        Ok(Self::File {
            stem: stem.to_string(),
            bytes: std::fs::read(path)?,
        })
    }
}

impl From<&str> for PageStyle {
    fn from(url: &str) -> Self {
        Self::Url(url.to_string())
    }
}

/// A URL the page loads from elsewhere, never a file to copy: one with `://`,
/// protocol-relative, or a `data:` / `blob:` URL.
pub fn is_remote_url(value: &str) -> bool {
    value.contains("://")
        || value.starts_with("//")
        || value.starts_with("data:")
        || value.starts_with("blob:")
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
        for style in &self.styles {
            match style {
                PageStyle::Url(url) => tags.push_str(&format!(
                    "\n  <link rel=\"stylesheet\" href=\"{}\">",
                    html_escape(url)
                )),
                PageStyle::File { bytes, .. } => tags.push_str(&format!(
                    "\n  <style>\n{}\n  </style>",
                    String::from_utf8_lossy(bytes).replace("</style", "<\\/style")
                )),
            }
        }
        for url in &self.scripts {
            tags.push_str(&format!(
                "\n  <script src=\"{}\"></script>",
                html_escape(url)
            ));
        }
        tags
    }

    /// `<link rel="modulepreload">` for each module, so the browser fetches and parses it
    /// while the classic scripts load instead of after the app script asks for it.
    fn module_preload_tags(&self) -> String {
        self.modules
            .iter()
            .map(|m| {
                format!(
                    "\n  <link rel=\"modulepreload\" href=\"{}\">",
                    html_escape(&m.url)
                )
            })
            .collect()
    }

    /// The split layout's copy: each local stylesheet becomes a hashed file the page links.
    fn with_style_files(&self) -> (Self, Vec<WebFile>) {
        let mut files = Vec::new();
        let mut libs = self.clone();
        for style in &mut libs.styles {
            if let PageStyle::File { stem, bytes } = style {
                let file = hashed_file(stem, "css", std::mem::take(bytes));
                *style = PageStyle::Url(url_path_segment(&file.name));
                files.push(file);
            }
        }
        (libs, files)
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

    // With the page's own stylesheets, the runtime's rules go in a cascade layer, so the
    // reset the runtime inserts after every `<link>` does not override them.
    let layered = !libs.styles.is_empty();
    let runtime_js = if layered {
        layer_reset_css(&WASM_RUNTIME_JS)
    } else {
        WASM_RUNTIME_JS.to_string()
    };
    let runtime_js = if minify {
        perry_codegen_js::minify::minify_js(&runtime_js)
    } else {
        runtime_js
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
        head = page_head(
            title,
            &format!("{}{}", inline_styles(layered), libs.head_tags())
        ),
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
    let (libs, style_files) = &libs.with_style_files();
    let css = hashed_file(SPLIT_RUNTIME_STEM, "css", layered_page_css().into_bytes());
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
    // resolved before the libraries are awaited. The module's fetch starts beside the
    // imports rather than after them; the program still starts only once both settle.
    let boot = match libs.modules_ready() {
        None => format!("bootPerryWasmFrom({wasm_url})"),
        Some(ready) => format!(
            "((wasm) => Promise.all([fetch(wasm), {ready}]).then(([response]) => bootPerryWasmFrom(response)))({wasm_url})"
        ),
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
                libs.head_tags() + &libs.module_preload_tags()
            )
        ),
        runtime = html_escape(&url_path_segment(&runtime.name)),
        app = html_escape(&url_path_segment(&app.name)),
    );
    let page = WebFile {
        name: format!("{stem}.html"),
        bytes: html.into_bytes(),
    };
    let mut files = vec![css, runtime, app, wasm];
    files.extend(style_files.iter().cloned());
    files.push(page);
    Ok(files)
}

fn split_runtime_js(minify: bool) -> String {
    let runtime =
        layer_reset_css(&WASM_RUNTIME_JS).replacen(RESET_STYLE_INSERT, RESET_STYLE_ADOPT, 1);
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

/// The cascade layer of the runtime's own rules. Unlayered rules beat layered ones whatever
/// their order, so a page stylesheet (`--web-css`) overrides the runtime's reset, which
/// the runtime adopts after every `<link>`. Without page rules the reset applies as before.
const RUNTIME_LAYER_OPEN: &str = "@layer perry-runtime {\n";
const RUNTIME_LAYER_CLOSE: &str = "}\n";

/// The split layout's stylesheet: the page's rules in the runtime's layer.
fn layered_page_css() -> String {
    format!("{RUNTIME_LAYER_OPEN}{PAGE_CSS}{RUNTIME_LAYER_CLOSE}")
}

/// The start and end of the runtime's CSS reset text.
const RESET_CSS_OPEN: &str = "  s.textContent = `\n";
const RESET_CSS_CLOSE: &str = "\n  `;\n  document.head.appendChild(s);";

/// `runtime` with its CSS reset in the runtime's layer.
fn layer_reset_css(runtime: &str) -> String {
    runtime
        .replacen(
            RESET_CSS_OPEN,
            &format!("{RESET_CSS_OPEN}{RUNTIME_LAYER_OPEN}"),
            1,
        )
        .replacen(
            RESET_CSS_CLOSE,
            &format!("\n{RUNTIME_LAYER_CLOSE}{}", &RESET_CSS_CLOSE[1..]),
            1,
        )
}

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

fn inline_styles(layered: bool) -> String {
    if layered {
        format!("<style>\n{}  </style>", layered_page_css())
    } else {
        format!("<style>\n{PAGE_CSS}  </style>")
    }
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
