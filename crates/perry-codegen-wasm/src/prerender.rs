//! `perry compile --target web --prerender`: the one place perry runs Node.
//!
//! The widgets of a web page are made by the JavaScript half of the runtime, so rendering
//! one at build time needs a JavaScript engine. [`render`] runs the page's script once in
//! `node`, against the small DOM in `prerender_driver.cjs`, which ships inside the perry
//! binary. Nothing else in perry needs Node, and without `--prerender` nothing looks for it.

use anyhow::{anyhow, bail, Context, Result};
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const DRIVER: &str = include_str!("prerender_driver.cjs");

/// How long the Node child may run before it is killed. The driver gives up on its own
/// after ten seconds without the DOM settling; this bounds everything else, a hang included.
pub const TIMEOUT: Duration = Duration::from_secs(60);

/// The `node` that `--prerender` runs: `PERRY_NODE` when set, else the first `node` on `PATH`.
pub fn find_node() -> Result<PathBuf> {
    find_node_in(std::env::var_os("PERRY_NODE"), std::env::var_os("PATH"))
}

fn find_node_in(perry_node: Option<OsString>, path: Option<OsString>) -> Result<PathBuf> {
    if let Some(node) = perry_node.filter(|n| !n.is_empty()) {
        let node = PathBuf::from(node);
        if node.is_file() {
            return Ok(node);
        }
        bail!(
            "--prerender runs the page in Node, and PERRY_NODE={} is not a file. Set PERRY_NODE \
             to a `node` executable, or unset it to use the `node` on PATH.",
            node.display()
        );
    }
    let exe = if cfg!(windows) { "node.exe" } else { "node" };
    path.and_then(|p| {
        std::env::split_paths(&p)
            .map(|d| d.join(exe))
            .find(|n| n.is_file())
    })
    .ok_or_else(|| {
        anyhow!(
            "--prerender runs the page in Node, and no `node` is on PATH. Install Node.js \
                 (https://nodejs.org) or set PERRY_NODE to its executable; without --prerender \
                 the page builds without Node."
        )
    })
}

/// A directory that is removed with everything in it when dropped.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Result<Self> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir =
            std::env::temp_dir().join(format!("perry-prerender-{}-{nanos}", std::process::id()));
        std::fs::create_dir(&dir).with_context(|| format!("creating {}", dir.display()))?;
        Ok(TempDir(dir))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Runs `script` and the module in `wasm_b64` in `node` and returns what the program rendered
/// into `#perry-root`, its elements numbered for adoption. The child is killed at `timeout`.
pub(crate) fn render(
    node: &Path,
    script: &str,
    wasm_b64: &str,
    timeout: Duration,
) -> Result<String> {
    let dir = TempDir::new()?;
    let driver = dir.0.join("prerender_driver.cjs");
    std::fs::write(&driver, DRIVER)?;
    std::fs::write(dir.0.join("page.js"), script)?;
    std::fs::write(dir.0.join("wasm.b64"), wasm_b64)?;
    let mut child = Command::new(node)
        .arg(&driver)
        .arg(&dir.0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("--prerender: starting {}", node.display()))?;
    // Read concurrently, so a page that logs a lot cannot block on a full pipe.
    let mut stderr = child.stderr.take().expect("piped");
    let reader = std::thread::spawn(move || {
        let mut out = String::new();
        let _ = stderr.read_to_string(&mut out);
        out
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            bail!(
                "--prerender: the page did not finish rendering in Node within {} s, so it was \
                 stopped",
                timeout.as_secs()
            );
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let log = reader.join().unwrap_or_default();
    if !status.success() {
        let tail: Vec<&str> = log.lines().rev().take(30).collect();
        let tail: Vec<&str> = tail.into_iter().rev().collect();
        bail!(
            "--prerender: rendering the page in Node failed ({status}):\n{}",
            tail.join("\n")
        );
    }
    std::fs::read_to_string(dir.0.join("root.html"))
        .context("--prerender: Node exited without writing the rendered page")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perry_node_naming_no_file_is_an_error_that_says_so() {
        let err = find_node_in(Some("/nonexistent/node".into()), std::env::var_os("PATH"))
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("PERRY_NODE=/nonexistent/node is not a file"),
            "{err}"
        );
    }

    #[test]
    fn no_node_on_path_is_an_error_that_says_what_to_do() {
        let err = find_node_in(None, Some("/nonexistent".into()))
            .unwrap_err()
            .to_string();
        assert!(err.contains("no `node` is on PATH"), "{err}");
        assert!(err.contains("PERRY_NODE"), "{err}");
    }

    // A child that never exits is killed at the deadline, and the build fails instead of
    // hanging.
    #[cfg(unix)]
    #[test]
    fn a_node_that_never_finishes_is_killed_at_the_timeout() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new().unwrap();
        let fake = dir.0.join("node");
        std::fs::write(&fake, "#!/bin/sh\nexec sleep 600\n").unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let started = Instant::now();
        let err = render(&fake, "", "", Duration::from_secs(1))
            .unwrap_err()
            .to_string();
        assert!(err.contains("within 1 s"), "{err}");
        assert!(started.elapsed() < Duration::from_secs(30));
    }
}
