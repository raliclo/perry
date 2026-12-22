use super::*;
use std::io::Write;
use std::process::{Command, Stdio};

const APP: &str = r#"
async function answer(): Promise<number> { return 41 + 1; }
console.log("start");
answer().then((n) => console.log("answer " + n));
"#;

const OTHER_APP: &str = r#"
declare function host_beep(n: number): void;
async function twice(s: string): Promise<string> { return s + s; }
twice("ab").then((s) => console.log(s));
host_beep(3);
"#;

fn modules(source: &str, name: &str) -> Vec<(String, Module)> {
    let file = format!("{name}.ts");
    let ast = perry_parser::parse_typescript(source, &file).unwrap();
    let module = perry_hir::lower::lower_module(&ast, name, &file).unwrap();
    vec![(name.to_string(), module)]
}

fn split(source: &str, stem: &str, minify: bool) -> Vec<WebFile> {
    compile_modules_to_wasm_split(
        &modules(source, stem),
        "Title <&>",
        minify,
        stem,
        &PageLibraries::default(),
    )
    .unwrap()
}

fn text(file: &WebFile) -> &str {
    std::str::from_utf8(&file.bytes).unwrap()
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The page as `compile_modules_to_wasm_html` wrote it before the split layout existed.
fn legacy_single_file_html(modules: &[(String, Module)], title: &str, minify: bool) -> String {
    let output = emit::compile_to_wasm_with_async(modules);
    let wasm_b64 = BASE64.encode(&output.wasm_bytes);
    let runtime_js = if minify {
        perry_codegen_js::minify::minify_js(&WASM_RUNTIME_JS)
    } else {
        WASM_RUNTIME_JS.to_string()
    };
    let async_inject = if output.async_js.is_empty() {
        String::new()
    } else {
        format!("\n// === Generated async function implementations ===\nconst __asyncFuncImpls = {{\n{}\n}};\n", output.async_js)
    };
    let ffi_comment = if output.ffi_imports.is_empty() {
        String::new()
    } else {
        format!(
            "\n// === FFI imports required (provide via __ffiImports or bootPerryWasm 2nd arg) ===\n// {}\n",
            output.ffi_imports.join(", ")
        )
    };
    format!(
        r#"<!DOCTYPE html>
<html>
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title}</title>
  <style>
    * {{ margin: 0; padding: 0; box-sizing: border-box; }}
    html, body {{ width: 100vw; height: 100vh; overflow: hidden; }}
    #perry-root {{ width: 100%; flex: 1 1 0%; min-height: 0; display: flex; flex-direction: column; overflow: hidden; }}
  </style>
</head>
<body>
  <div id="perry-root"></div>
  <script>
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
        title = html_escape(title),
    )
}

#[test]
fn single_file_page_is_unchanged() {
    for (source, name) in [(APP, "app"), (OTHER_APP, "other")] {
        let modules = modules(source, name);
        for minify in [false, true] {
            assert_eq!(
                compile_modules_to_wasm_html(&modules, "Title <&>", minify).unwrap(),
                legacy_single_file_html(&modules, "Title <&>", minify),
                "{name} minify={minify}"
            );
        }
    }
}

#[test]
fn split_layout_writes_five_files_named_for_their_content() {
    for minify in [false, true] {
        let files = split(APP, "app", minify);
        let names: Vec<&str> = files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names.len(), 5, "{names:?}");
        for (file, (stem, ext)) in files[..4].iter().zip([
            ("perry-runtime", "css"),
            ("perry-runtime", "js"),
            ("app", "js"),
            ("app", "wasm"),
        ]) {
            let hash = file
                .name
                .strip_prefix(&format!("{stem}."))
                .and_then(|rest| rest.strip_suffix(&format!(".{ext}")))
                .unwrap_or_else(|| panic!("{} is not {stem}.<hash>.{ext}", file.name));
            assert_eq!(hash.len(), 12, "{}", file.name);
            assert_eq!(hash, &sha256_hex(&file.bytes)[..12], "{}", file.name);
        }
        assert_eq!(names[4], "app.html");
        assert!(files[3].bytes.starts_with(b"\0asm"));
    }
}

#[test]
fn runtime_file_is_shared_by_every_app_and_minify_setting_changes_it() {
    let (a, b) = (split(APP, "app", false), split(OTHER_APP, "other", false));
    assert_eq!(a[..2], b[..2]);
    assert_ne!(a[2].bytes, b[2].bytes);
    assert_ne!(a[3].bytes, b[3].bytes);
    let (am, bm) = (split(APP, "app", true), split(OTHER_APP, "other", true));
    assert_eq!(am[..2], bm[..2]);
    assert_eq!(am[0], a[0]);
    assert_ne!(am[1].name, a[1].name);
    assert!(text(&am[1]).len() < text(&a[1]).len());
    assert!(text(&am[1]).contains("bootPerryWasmFrom"));
    assert!(text(&am[1]).contains("function bootPerryWasm("));
}

#[test]
fn page_loads_only_the_hashed_scripts_in_order_with_no_inline_script() {
    let files = split(OTHER_APP, "other", true);
    let page = text(&files[4]);
    let tags: Vec<&str> = page
        .match_indices("<script")
        .map(|(i, _)| &page[i..])
        .collect();
    assert_eq!(tags.len(), 2, "{page}");
    assert!(tags[0].starts_with(&format!("<script src=\"{}\"></script>", files[1].name)));
    assert!(tags[1].starts_with(&format!("<script src=\"{}\"></script>", files[2].name)));
    assert!(page.contains(&format!(
        "<link rel=\"stylesheet\" href=\"{}\">",
        files[0].name
    )));
    assert!(!page.contains("<style") && !page.contains(" style="));
    assert!(page.contains(r#"<div id="perry-root"></div>"#));
    assert!(page.contains("<title>Title &lt;&amp;&gt;</title>"));
    assert!(!page.contains("__perryWasmB64") && !page.contains(".wasm"));
    let app = text(&files[2]);
    assert!(app.contains(&format!(
        "new URL(\"{}\", document.currentScript.src)",
        files[3].name
    )));
    assert!(app.contains("const __asyncFuncImpls = {"));
    assert!(app.contains("// host_beep"), "{app}");
}

#[test]
fn file_names_are_url_safe_in_the_page_and_the_boot_call() {
    let files = split(APP, "my app#1", false);
    assert!(files[2].name.starts_with("my app#1."));
    assert!(text(&files[4]).contains("<script src=\"my%20app%231."));
    assert!(text(&files[2]).contains("new URL(\"my%20app%231."));
}

/// The split boot repeats bootPerryWasm's work after instantiation; they must not drift.
#[test]
fn split_boot_runs_the_same_start_sequence_as_bootperrywasm() {
    let boot = &WASM_RUNTIME_JS[WASM_RUNTIME_JS
        .find("async function bootPerryWasm(")
        .unwrap()..];
    let tail = &boot[boot.find("  wasmInstance = instance;").unwrap()..];
    assert!(tail.trim_end().ends_with('}'));
    assert!(
        WASM_BOOT_SPLIT_JS.trim_end().ends_with(tail.trim_end()),
        "wasm_boot_split.js must end with bootPerryWasm's start sequence"
    );
}

#[test]
fn split_runtime_adopts_the_css_reset_instead_of_inserting_a_style_element() {
    assert_eq!(WASM_RUNTIME_JS.matches(RESET_STYLE_INSERT).count(), 1);
    for minify in [false, true] {
        let runtime = split_runtime_js(minify);
        assert!(!runtime.contains("document.head.appendChild(s);\n})();"));
        assert!(!runtime.contains("document.head.appendChild(s);})();"));
        assert!(runtime.contains("__perryAdoptStyle(s)"));
    }
    assert!(
        compile_modules_to_wasm_html(&modules(APP, "app"), "t", false)
            .unwrap()
            .contains(RESET_STYLE_INSERT)
    );
}

/// Runs the split runtime and the generated app script in Node, the module served by a
/// stand-in `fetch` with `content_type`, and returns stdout.
fn run_split_in_node(files: &[WebFile], content_type: &str, after: &str) -> String {
    run_split_in_node_at(files, content_type, after, "https://example.test/site/")
}

/// `run_split_in_node` with the page at `base_uri`, against which `--web-module` URLs resolve.
fn run_split_in_node_at(
    files: &[WebFile],
    content_type: &str,
    after: &str,
    base_uri: &str,
) -> String {
    let script = format!(
        r#"
globalThis.window = globalThis;
const stub = {{appendChild() {{}}, style: {{}}}};
globalThis.document = {{createElement: () => ({{...stub}}), getElementById: () => null, head: stub, body: stub,
  baseURI: {base_uri:?}, currentScript: {{src: "https://example.test/site/{app}"}}}};
const wasmBytes = Buffer.from("{wasm_b64}", "base64");
const fetched = [];
globalThis.fetch = async (url) => {{
  fetched.push(String(url));
  globalThis.SIDE_AT_FETCH ??= String(globalThis.SIDE);
  return new Response(wasmBytes, {{headers: {{"Content-Type": {content_type:?}}}}});
}};
{runtime}
{app_js}
setTimeout(() => {{
  console.log("fetched " + fetched.join(" "));
{after}
}}, 50);
"#,
        app = files[2].name,
        wasm_b64 = BASE64.encode(&files[3].bytes),
        runtime = text(&files[1]),
        app_js = text(&files[2]),
    );
    let mut child = Command::new("node")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Node is required for WASM semantics tests");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(
        result.status.success() && result.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap().trim().to_string()
}

#[test]
fn app_script_boots_the_module_from_its_url_streaming_or_not() {
    for minify in [false, true] {
        let files = split(APP, "app", minify);
        let expected = format!(
            "start\nanswer 42\nfetched https://example.test/site/{}",
            files[3].name
        );
        for content_type in ["application/wasm", "application/octet-stream"] {
            assert_eq!(
                run_split_in_node(&files, content_type, ""),
                expected,
                "{content_type} minify={minify}"
            );
        }
    }
}

#[test]
fn thread_pool_reads_the_fetched_module_through_perry_wasm_b64() {
    let files = split(APP, "app", false);
    for content_type in ["application/wasm", "text/plain"] {
        let out = run_split_in_node(
            &files,
            content_type,
            r#"  console.log("same " + Buffer.from(window.__perryWasmB64, "base64").equals(wasmBytes));"#,
        );
        assert!(out.ends_with("same true"), "{content_type}: {out}");
    }
}

fn libs() -> PageLibraries {
    PageLibraries {
        styles: vec!["lib/a.css".into()],
        scripts: vec![
            "lib/one.js".into(),
            "https://cdn.test/two.js?a=1&b=2".into(),
        ],
        modules: vec![
            ModuleLibrary::parse("LIB=lib.mjs"),
            ModuleLibrary::parse("side.mjs?x=1"),
        ],
    }
}

const LIB_APP: &str = r#"
const g: any = globalThis;
console.log("lib " + g.LIB.answer + " side " + g.SIDE);
"#;

#[test]
fn web_module_spec_names_a_global_only_with_an_identifier_prefix() {
    let parse = |s| ModuleLibrary::parse(s);
    let m = parse("THREE=./three.module.js");
    assert_eq!(
        (m.global.as_deref(), m.url.as_str()),
        (Some("THREE"), "./three.module.js")
    );
    let m = parse("./mod.js?v=2");
    assert_eq!((m.global, m.url.as_str()), (None, "./mod.js?v=2"));
    let m = parse("lib/x.js");
    assert_eq!((m.global, m.url.as_str()), (None, "lib/x.js"));
    let m = parse("$_a1=u=v");
    assert_eq!((m.global.as_deref(), m.url.as_str()), (Some("$_a1"), "u=v"));
    assert_eq!(parse("1a=x").global, None);
    assert_eq!(parse("A=").global, None);
}

#[test]
fn split_page_links_libraries_before_perry_with_no_inline_script() {
    let files = compile_modules_to_wasm_split(&modules(LIB_APP, "app"), "t", false, "app", &libs())
        .unwrap();
    let page = text(&files[4]);
    let order = [
        format!("<link rel=\"stylesheet\" href=\"{}\">", files[0].name),
        "<link rel=\"stylesheet\" href=\"lib/a.css\">".to_string(),
        "<script src=\"lib/one.js\"></script>".to_string(),
        "<script src=\"https://cdn.test/two.js?a=1&amp;b=2\"></script>".to_string(),
        format!("<script src=\"{}\"></script>", files[1].name),
        format!("<script src=\"{}\"></script>", files[2].name),
    ];
    let at: Vec<usize> = order
        .iter()
        .map(|tag| {
            page.find(tag.as_str())
                .unwrap_or_else(|| panic!("{tag} in {page}"))
        })
        .collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{page}");
    assert_eq!(page.matches("<script").count(), 4, "{page}");
    assert!(!page.contains("<style") && !page.contains("<script>"));
    let preloads = [
        "<link rel=\"modulepreload\" href=\"lib.mjs\">",
        "<link rel=\"modulepreload\" href=\"side.mjs?x=1\">",
    ];
    for tag in preloads {
        let at = page.find(tag).unwrap_or_else(|| panic!("{tag} in {page}"));
        assert!(
            at < page.find("<script src=\"perry-runtime").unwrap(),
            "{page}"
        );
    }
    assert_eq!(
        page.matches("lib.mjs").count(),
        1,
        "modules run from the app script; the page only preloads them"
    );
}

#[test]
fn split_app_script_fetches_the_module_while_the_imports_load() {
    let dir = module_dir();
    let base = format!("file://{}/", dir.display());
    let files = compile_modules_to_wasm_split(&modules(LIB_APP, "app"), "t", false, "app", &libs())
        .unwrap();
    let out = run_split_in_node_at(
        &files,
        "application/wasm",
        r#"  console.log("side at fetch " + globalThis.SIDE_AT_FETCH);"#,
        &base,
    );
    assert!(out.starts_with("lib 42 side set\n"), "{out}");
    assert!(out.ends_with("side at fetch undefined"), "{out}");
}

fn module_dir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("perry-web-libs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("lib.mjs"), "export const answer = 42;\n").unwrap();
    std::fs::write(dir.join("side.mjs"), "globalThis.SIDE = 'set';\n").unwrap();
    dir
}

#[test]
fn split_app_script_imports_modules_in_order_before_the_program_runs() {
    let dir = module_dir();
    let base = format!("file://{}/", dir.display());
    for minify in [false, true] {
        let files =
            compile_modules_to_wasm_split(&modules(LIB_APP, "app"), "t", minify, "app", &libs())
                .unwrap();
        let out = run_split_in_node_at(&files, "application/wasm", "", &base);
        assert_eq!(
            out,
            format!(
                "lib 42 side set\nfetched https://example.test/site/{}",
                files[3].name
            ),
            "minify={minify}"
        );
    }
}

#[test]
fn single_page_runs_scripts_before_perry_and_awaits_modules() {
    let dir = module_dir();
    let mut libs = libs();
    libs.scripts.push("x</script><script>alert(1)".into());
    libs.modules.push(ModuleLibrary::parse("Q=q</script>.mjs"));
    let html =
        compile_modules_to_wasm_html_with(&modules(LIB_APP, "app"), "t", false, &libs).unwrap();
    let tags = html.find("<script src=\"lib/one.js\"></script>").unwrap();
    assert!(tags < html.find("<script>\n").unwrap());
    assert!(html.contains("<link rel=\"stylesheet\" href=\"lib/a.css\">"));
    assert!(html.contains("<script src=\"x&lt;/script&gt;&lt;script&gt;alert(1)\"></script>"));
    assert!(html.contains(r#"["Q", "q\u003c/script>.mjs"]"#), "{html}");
    assert_eq!(html.matches("</script>").count(), 5);

    libs.scripts.clear();
    libs.modules.pop();
    let html =
        compile_modules_to_wasm_html_with(&modules(LIB_APP, "app"), "t", false, &libs).unwrap();
    let mut inline = html
        .split("<script>\n")
        .skip(1)
        .map(|s| s.split("</script>").next().unwrap());
    let (runtime, boot) = (inline.next().unwrap(), inline.next().unwrap());
    assert!(boot.contains(".then(() => bootPerryWasm(window.__perryWasmB64))"));
    let script = format!(
        r#"
globalThis.window = globalThis;
const stub = {{appendChild() {{}}, style: {{}}}};
globalThis.document = {{createElement: () => ({{...stub}}), getElementById: () => null, head: stub, body: stub,
  baseURI: "file://{dir}/"}};
{runtime}
{boot}
"#,
        dir = dir.display(),
    );
    let mut child = Command::new("node")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Node is required for WASM semantics tests");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        String::from_utf8(result.stdout).unwrap().trim(),
        "lib 42 side set"
    );
}

const SCROLL_CSS: &str = "html, body, #perry-root { overflow: auto; height: auto; }\n";

fn local_css_libs() -> PageLibraries {
    PageLibraries {
        styles: vec![
            PageStyle::File {
                stem: "scroll".into(),
                bytes: SCROLL_CSS.as_bytes().to_vec(),
            },
            "https://cdn.test/x.css".into(),
        ],
        ..PageLibraries::default()
    }
}

// A local `--web-css` file is written beside the page under a hashed name, which the
// page links after the runtime's stylesheet; a remote one stays a link.
#[test]
fn split_layout_writes_a_local_stylesheet_under_a_hashed_name() {
    let files =
        compile_modules_to_wasm_split(&modules(APP, "app"), "t", false, "app", &local_css_libs())
            .unwrap();
    assert_eq!(files.len(), 6);
    let css = &files[4];
    let hash = css
        .name
        .strip_prefix("scroll.")
        .and_then(|r| r.strip_suffix(".css"))
        .unwrap();
    assert_eq!(hash, &sha256_hex(SCROLL_CSS.as_bytes())[..12]);
    assert_eq!(css.bytes, SCROLL_CSS.as_bytes());
    let page = text(&files[5]);
    let runtime_css = page.find(&format!("href=\"{}\"", files[0].name)).unwrap();
    let local = page
        .find(&format!("<link rel=\"stylesheet\" href=\"{}\">", css.name))
        .unwrap();
    let remote = page
        .find("<link rel=\"stylesheet\" href=\"https://cdn.test/x.css\">")
        .unwrap();
    assert!(runtime_css < local && local < remote, "{page}");
    assert!(!page.contains("<style"), "{page}");
}

#[test]
fn web_css_argument_reads_a_local_file_and_keeps_urls() {
    let dir = module_dir();
    let path = dir.join("scroll.css");
    std::fs::write(&path, SCROLL_CSS).unwrap();
    assert_eq!(
        PageStyle::from_arg(path.to_str().unwrap()).unwrap(),
        PageStyle::File {
            stem: "scroll".into(),
            bytes: SCROLL_CSS.as_bytes().to_vec()
        }
    );
    for url in [
        "https://cdn.test/a.css",
        "//cdn.test/a.css",
        "data:text/css,a{}",
        "lib/missing.css",
    ] {
        assert_eq!(
            PageStyle::from_arg(url).unwrap(),
            PageStyle::Url(url.into())
        );
    }
}

// The runtime's rules are in the `perry-runtime` cascade layer in the split layout, so an
// unlayered page stylesheet overrides `overflow: hidden` though the runtime adopts its
// reset after every `<link>`. The single-file page layers them only when it has page
// stylesheets, and inlines a local one.
#[test]
fn runtime_rules_are_in_a_cascade_layer_page_styles_override() {
    let files = split(APP, "app", false);
    assert!(
        text(&files[0]).starts_with("@layer perry-runtime {\n"),
        "{}",
        text(&files[0])
    );
    assert!(text(&files[0]).trim_end().ends_with('}'));
    for minify in [false, true] {
        let runtime = split_runtime_js(minify);
        assert!(
            runtime.contains("@layer perry-runtime {"),
            "minify={minify}"
        );
        assert!(runtime.contains("__perryAdoptStyle(s)"));
    }
    let reset = layer_reset_css(&WASM_RUNTIME_JS);
    let open = reset.find("@layer perry-runtime {\n*, *::before").unwrap();
    let close = reset
        .find("progress { width: 100%; }\n}\n  `;\n  document.head.appendChild(s);")
        .unwrap();
    assert!(open < close);

    assert!(
        !compile_modules_to_wasm_html(&modules(APP, "app"), "t", false)
            .unwrap()
            .contains("@layer")
    );
    let html =
        compile_modules_to_wasm_html_with(&modules(APP, "app"), "t", false, &local_css_libs())
            .unwrap();
    assert_eq!(html.matches("@layer perry-runtime {").count(), 2, "{html}");
    let inline = html
        .find(&format!("<style>\n{SCROLL_CSS}\n  </style>"))
        .unwrap();
    assert!(html.find("<style>\n@layer perry-runtime {").unwrap() < inline);
    assert!(inline < html.find("https://cdn.test/x.css").unwrap());
}
