//! `declare function` on `--target web-runtime`: the page implements it.
use super::super::CompilationContext;
use std::path::PathBuf;

/// Points each module's calls to its own `declare function`s at a host import.
/// `js_*` / `perry_*` names, `perry.nativeLibrary` symbols and the names the
/// compiler implements itself still link, as on native.
/// Returns whether any module has one, or reads a page global through an
/// ambient `declare const`/`let`/`var` in its own source.
pub(super) fn bind_declares(
    ctx: &CompilationContext,
    modules: &[PathBuf],
    options: &mut [Result<perry_codegen::CompileOptions, String>],
) -> bool {
    let mut any = false;
    for (path, options) in modules.iter().zip(options) {
        let (Some(module), Ok(options)) = (ctx.native_modules.get(path), options) else {
            continue;
        };
        any |= declares_page_global(path);
        for (name, ..) in &module.extern_funcs {
            let linked = name.starts_with("js_")
                || name.starts_with("perry_")
                || perry_hir::is_builtin_function(name)
                // The other names `lower_call/extern_func.rs` answers without a symbol.
                || matches!(
                    name.as_str(),
                    "getAppVersion" | "getAppBuildNumber" | "getBundleId"
                )
                || options
                    .native_library_functions
                    .iter()
                    .any(|(symbol, ..)| symbol == name);
            if !linked {
                options
                    .import_function_ffi_aliases
                    .insert(name.clone(), perry_codegen::web_ffi::alias(name));
                any = true;
            }
        }
    }
    any
}

/// Whether the source at `path` declares an ambient binding the page supplies.
/// The compile-time constants keep their binding and need no page.
fn declares_page_global(path: &std::path::Path) -> bool {
    let Ok(source) = std::fs::read_to_string(path) else {
        return false;
    };
    source.lines().any(|line| {
        let line = line.trim_start().trim_start_matches("export ");
        ["declare const ", "declare let ", "declare var "]
            .iter()
            .any(|prefix| {
                line.strip_prefix(prefix).is_some_and(|rest| {
                    !rest.starts_with("__platform__") && !rest.starts_with("__plugins__")
                })
            })
    })
}

#[cfg(test)]
mod tests {
    use super::declares_page_global;

    fn declares(source: &str) -> bool {
        let path = std::env::temp_dir().join(format!("perry-page-global-{}.ts", std::process::id()));
        std::fs::write(&path, source).unwrap();
        let answer = declares_page_global(&path);
        std::fs::remove_file(&path).unwrap();
        answer
    }

    #[test]
    fn an_ambient_binding_names_a_page_global_and_a_compile_time_constant_does_not() {
        assert!(declares("declare const React: any;\nReact.version;\n"));
        assert!(declares("  export declare let x: number;\n"));
        assert!(!declares("declare const __platform__: number;\n"));
        assert!(!declares("const declared = 1;\n// declare const R in a comment is not at the start\n"));
    }
}
