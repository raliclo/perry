//! `perry compile --next`: the folder of the program can be moved. The server
//! finds its pages, static files and packages beside itself, not in the folder
//! it was compiled in.
//!
//! The site is a small stand-in with the files that `--next` checks and the
//! path use of Next's own `server.js`: `__dirname`, `process.chdir`, and
//! `require` of a page by a path that is only known at run time.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

const SERVER: &str = r#"const path = require('path')
const fs = require('fs')
const http = require('http')
const dir = path.join(__dirname)
process.env.NODE_ENV = 'production'
process.chdir(__dirname)
const { name } = require('helper')
const manifest = JSON.parse(fs.readFileSync(path.join(dir, '.next/pages-manifest.json'), 'utf8'))
const files = { '/_next/static/a.js': '.next/static/a.js', '/logo.svg': 'public/logo.svg' }
const server = http.createServer((req, res) => {
  if (req.url === '/') return res.end(require(path.join(dir, '.next/server', manifest['/'])).render(name))
  fs.readFile(path.resolve(files[req.url] ?? 'missing'), (err, data) => {
    res.statusCode = err ? 404 : 200
    res.end(err ? err.code : data)
  })
})
server.listen(0, '127.0.0.1', async () => {
  const base = `http://127.0.0.1:${server.address().port}`
  for (const url of ['/', '/_next/static/a.js', '/logo.svg', '/other']) {
    const res = await fetch(base + url)
    console.log(url, res.status, await res.text())
  }
  console.log('same folder', fs.realpathSync(dir) === fs.realpathSync(process.cwd()), fs.realpathSync(dir))
  server.close()
  process.exit(0)
})
"#;

fn put(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn a_moved_folder_serves_its_own_files() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let site = root.join("site");
    put(&site, ".next/BUILD_ID", "one");
    put(&site, ".next/static/a.js", "static file");
    put(&site, "public/logo.svg", "public file");
    let inside = site.join(".next/standalone");
    put(&inside, "server.js", SERVER);
    put(&inside, ".next/BUILD_ID", "one");
    put(&inside, ".next/server/webpack-runtime.js", "");
    put(
        &inside,
        ".next/server/pages/index.js",
        "exports.render = (name) => `page by ${name}`\n",
    );
    put(
        &inside,
        ".next/pages-manifest.json",
        r#"{"/":"pages/index.js"}"#,
    );
    put(
        &inside,
        ".next/required-server-files.json",
        r#"{"config":{"distDir":"./.next","experimental":{}}}"#,
    );
    put(
        &inside,
        "node_modules/helper/package.json",
        r#"{"name":"helper","main":"index.js"}"#,
    );
    put(
        &inside,
        "node_modules/helper/index.js",
        "exports.name = 'helper'\n",
    );
    put(
        &inside,
        "node_modules/next/package.json",
        r#"{"name":"next","version":"16.5.3"}"#,
    );
    put(
        &inside,
        "node_modules/next/dist/lib/needs-experimental-react.js",
        "function needsExperimentalReact(config) {\n    const { taint } = config.experimental || {};\n    return Boolean(taint);\n}\n",
    );

    let old = root.join("old");
    let compiled = Command::new(env!("CARGO_BIN_EXE_perry"))
        .args(["compile", "--next"])
        .arg(&site)
        .arg("-o")
        .arg(&old)
        .output()
        .expect("run perry");
    assert!(
        compiled.status.success(),
        "compile failed:\n{}",
        String::from_utf8_lossy(&compiled.stderr)
    );

    let new = root.join("new place");
    fs::rename(&old, &new).unwrap();
    fs::remove_dir_all(&site).unwrap();
    // What still looks in the old folder must fail, not find a copy.
    fs::create_dir(&old).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&old, fs::Permissions::from_mode(0)).unwrap();
    }

    let program = fs::read_dir(&new)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.file_stem().is_some_and(|name| name == "server-perry"))
        .expect("the program");
    let mut run = Command::new(program)
        .current_dir(&root)
        .stdout(Stdio::piped())
        .spawn()
        .expect("start the server");
    let lines: Vec<String> = BufReader::new(run.stdout.take().unwrap())
        .lines()
        .map(|line| line.unwrap())
        .collect();
    assert!(run.wait().unwrap().success());
    assert_eq!(
        lines[..4],
        [
            "/ 200 page by helper",
            "/_next/static/a.js 200 static file",
            "/logo.svg 200 public file",
            "/other 404 ENOENT",
        ]
    );
    assert!(
        lines[4].starts_with("same folder true ") && lines[4].ends_with("new place"),
        "{}",
        lines[4]
    );
}
