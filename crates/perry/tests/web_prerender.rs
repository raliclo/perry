//! `perry compile --target web --prerender`: the page is rendered at build time in Node and
//! written into the HTML, and the flag needs Node only when it is given.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const APP: &str = r#"
import { App, Text, TextField, Toggle, VStack } from "perry/ui";
App({ title: "t", width: 320, height: 240, body: VStack(4, [
  Text("Name $& </div> <script>"),
  TextField("name", (s: string) => { console.log("typed", s); }),
  Toggle("agree", (on: boolean) => { console.log("agree", on); }),
]) });
"#;

fn project() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("app.ts"), APP).unwrap();
    let out = dir.path().join("app.html");
    (dir, out)
}

fn perry(dir: &Path, args: &[&str], node: Option<&str>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_perry"));
    cmd.current_dir(dir).arg("compile").arg("app.ts").args(args);
    match node {
        Some(node) => cmd.env("PERRY_NODE", node),
        None => cmd.env_remove("PERRY_NODE"),
    };
    cmd.output().unwrap()
}

fn node_available() -> bool {
    Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

#[test]
fn prerender_writes_the_rendered_widgets_into_the_page() {
    if !node_available() {
        eprintln!("skipped: --prerender needs `node` on PATH, and there is none");
        return;
    }
    let (dir, out) = project();
    let run = perry(
        dir.path(),
        &["--target", "web", "--prerender", "-o", "app.html"],
        None,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let html = std::fs::read_to_string(&out).unwrap();
    // The rendered text is escaped where it is written; `$&` is not a replacement pattern.
    for expected in [
        r#"<div id="perry-root" data-perry-prerendered><div data-perry-id="6""#,
        r#"<span data-perry-id="1">Name $&amp; &lt;/div&gt; &lt;script&gt;</span>"#,
        r#"<input data-perry-id="2" type="text" placeholder="name">"#,
        r#"<input data-perry-id="4" type="checkbox">"#,
        r#"<span data-perry-id="5">agree</span></label></div></div>"#,
    ] {
        assert!(html.contains(expected), "missing {expected} in\n{html}");
    }
    assert_eq!(html.matches("id=\"perry-root\"").count(), 1);
}

#[test]
fn without_node_prerender_fails_with_what_to_do_and_writes_nothing() {
    let (dir, out) = project();
    let run = perry(
        dir.path(),
        &["--target", "web", "--prerender", "-o", "app.html"],
        Some("/nonexistent/node"),
    );
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(!run.status.success());
    assert!(
        stderr.contains("PERRY_NODE=/nonexistent/node is not a file"),
        "{stderr}"
    );
    assert!(!out.exists());
}

// Node is looked for only under --prerender.
#[test]
fn a_web_build_without_prerender_does_not_need_node() {
    let (dir, out) = project();
    let run = perry(
        dir.path(),
        &["--target", "web", "-o", "app.html"],
        Some("/nonexistent/node"),
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(std::fs::read_to_string(&out)
        .unwrap()
        .contains(r#"<div id="perry-root"></div>"#));
}

#[test]
fn prerender_is_refused_without_the_web_target() {
    let (dir, _out) = project();
    let run = perry(dir.path(), &["--prerender", "-o", "app"], None);
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(!run.status.success());
    assert!(stderr.contains("needs --target web"), "{stderr}");
}
