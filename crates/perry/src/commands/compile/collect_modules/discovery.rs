//! Module-graph discovery helpers: filesystem walks and the predicates that
//! decide whether a discovered file belongs in the native AOT graph.

use anyhow::{anyhow, Result};
use std::fs;
use std::path::{Path, PathBuf};

use super::CompilationContext;

/// Next.js wall 54 (part 2): recursively gather every `*.js` file under `dir`
/// (page/route loaders + turbopack chunks). Symlinks are not followed; errors
/// reading a subdirectory are skipped silently (best-effort discovery).
pub(super) fn collect_js_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            collect_js_files_recursive(&path, out);
        } else if file_type.is_file() && path.extension().and_then(|e| e.to_str()) == Some("js") {
            out.push(path);
        }
    }
}

/// The file `next build` writes into its output directory; its
/// `config.distDir` names that directory relative to the app root.
const NEXT_REQUIRED_SERVER_FILES: &str = "required-server-files.json";

/// Next.js wall 54 (part 2): the `server` directories of the Next.js build
/// output beside a standalone entry. The output directory is the app's
/// `distDir`, which is `.next` unless next.config sets it; the build records
/// it as `config.distDir` in the `required-server-files.json` it writes into
/// that directory, so an immediate subdirectory of `entry_dir` holding that
/// file names it. Without one, `.next` is assumed. A file that is not JSON
/// with a string `config.distDir` is an error rather than a guess: skipping
/// it would compile the server without its page and route modules.
pub(super) fn nextjs_server_dirs(entry_dir: &Path) -> Result<Vec<PathBuf>> {
    let mut dist_dirs = Vec::new();
    if let Ok(entries) = fs::read_dir(entry_dir) {
        let mut manifests: Vec<PathBuf> = entries
            .flatten()
            .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
            .filter(|entry| entry.file_name() != "node_modules")
            .map(|entry| entry.path().join(NEXT_REQUIRED_SERVER_FILES))
            .filter(|manifest| manifest.is_file())
            .collect();
        manifests.sort();
        for manifest in manifests {
            dist_dirs.push(entry_dir.join(next_dist_dir(&manifest)?));
        }
    }
    if dist_dirs.is_empty() {
        dist_dirs.push(entry_dir.join(".next"));
    }
    let mut server_dirs: Vec<PathBuf> = dist_dirs
        .into_iter()
        .filter_map(|dir| dir.join("server").canonicalize().ok())
        .filter(|dir| dir.is_dir())
        .collect();
    server_dirs.sort();
    server_dirs.dedup();
    Ok(server_dirs)
}

fn next_dist_dir(manifest: &Path) -> Result<String> {
    let text = fs::read_to_string(manifest).map_err(|e| {
        anyhow!(
            "Next.js standalone: cannot read {}: {e}",
            manifest.display()
        )
    })?;
    let json: serde_json::Value = serde_json::from_str(&text).map_err(|e| {
        anyhow!(
            "Next.js standalone: {} is not valid JSON: {e}",
            manifest.display()
        )
    })?;
    json.pointer("/config/distDir")
        .and_then(serde_json::Value::as_str)
        .filter(|dir| !dir.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| {
            anyhow!(
                "Next.js standalone: {} has no string `config.distDir`; cannot locate the \
                 build's server directory",
                manifest.display()
            )
        })
}

/// Next.js wall 54 (part 2): the `.next/server/**` predicate, shared with
/// codegen (the entry decides the `globalThis.AsyncLocalStorage` seed by it).
pub(crate) use perry_codegen::is_nextjs_runtime_module;

/// #6769 / #8518: a statically resolved import must be compiled natively —
/// Perry has no runtime JavaScript engine for it to fall back to. Promote the
/// FILE alone when the host trust policy allows its package. `compilePackages`
/// remains an eager whole-package routing hint, but it must not also be a
/// second, ever-growing list of every ordinary JS file reached by the graph.
/// A runtime-computed load inside an unauthorized package still routes to the
/// V8-free refusal gate. Both promotion sites — the import walk and the
/// re-export walk — ask this, so the boundary cannot drift between them.
pub(super) fn aot_promotion_is_authorized(resolved_path: &Path, ctx: &CompilationContext) -> bool {
    perry_hir::package_name_for_source_path(&resolved_path.to_string_lossy()).is_none_or(
        |package| {
            super::super::allowlist_matches(&package, &ctx.allow_compile_packages)
                // Automatic whole-package routing deliberately omits Node
                // native addons, but a package can expose a pure JS/TS helper
                // subpath. A static edge to that exact file is safe to
                // AOT-promote; collection still rejects any `.node` file it
                // actually reaches.
                || ctx.auto_skipped_node_addon_packages.contains(&package)
        },
    )
}

#[cfg(test)]
#[path = "discovery_tests.rs"]
mod tests;
