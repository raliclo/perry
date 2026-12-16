//! `declare function` on `--target web-runtime`: the page implements it.
use super::super::CompilationContext;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Points each module's calls to its own `declare function`s at a host import.
/// `js_*` / `perry_*` names, `perry.nativeLibrary` symbols and the names the
/// compiler implements itself still link, as on native.
/// Every name bound to the page gets one compile warning, unless `quiet`.
/// Returns whether any module has one.
pub(super) fn bind_declares(
    ctx: &CompilationContext,
    modules: &[PathBuf],
    options: &mut [Result<perry_codegen::CompileOptions, String>],
    quiet: bool,
) -> bool {
    // Each name the page must supply, with the first module declaring it.
    let mut unbound: BTreeMap<&str, &Path> = BTreeMap::new();
    for (path, options) in modules.iter().zip(options) {
        let (Some(module), Ok(options)) = (ctx.native_modules.get(path), options) else {
            continue;
        };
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
                unbound.entry(name).or_insert(path);
            }
        }
    }
    if !quiet && !unbound.is_empty() {
        let cwd = std::env::current_dir().ok();
        let mut declared: Vec<_> = unbound
            .iter()
            .map(|(name, path)| {
                let line = std::fs::read_to_string(path)
                    .ok()
                    .and_then(|text| declare_line(&text, name));
                (*path, line, *name)
            })
            .collect();
        declared.sort();
        let declared: Vec<(&str, String)> = declared
            .into_iter()
            .map(|(path, line, name)| (name, location(path, line, cwd.as_deref())))
            .collect();
        eprint!("{}", warning(&declared));
    }
    !unbound.is_empty()
}

const DECLARED: &str = "declared with 'declare function' but";
const UNIMPLEMENTED: &str = "no implementation for --target web";
const AT_RUN_TIME: &str = "looked up in globalThis.__ffiImports at run time and throws a \
     TypeError if the page does not provide it";

/// The warning for `declared` (name, location) pairs: one line per name, or
/// one line naming the count and an indented list once there are more than three.
fn warning(declared: &[(&str, String)]) -> String {
    if declared.len() <= 3 {
        return declared
            .iter()
            .map(|(name, at)| {
                format!(
                    "warning: '{name}' is {DECLARED} has {UNIMPLEMENTED}; it is {AT_RUN_TIME} ({at})\n"
                )
            })
            .collect();
    }
    let mut text = format!(
        "warning: {} functions are {DECLARED} have {UNIMPLEMENTED}; each is {AT_RUN_TIME}:\n",
        declared.len()
    );
    for (name, at) in declared {
        text.push_str(&format!("  {name} ({at})\n"));
    }
    text
}

/// `file:line`, relative to `cwd` when the file is inside it.
fn location(path: &Path, line: Option<usize>, cwd: Option<&Path>) -> String {
    let shown = cwd
        .and_then(|cwd| path.strip_prefix(cwd.canonicalize().ok()?).ok())
        .unwrap_or(path);
    match line {
        Some(line) => format!("{}:{line}", shown.display()),
        None => shown.display().to_string(),
    }
}

/// The 1-based line of `function <name>`: the first such line that also says
/// `declare`, else the first at all (a `declare module` / `declare global` body).
fn declare_line(text: &str, name: &str) -> Option<usize> {
    let names = |line: &str| {
        line.match_indices("function").any(|(at, _)| {
            let rest = &line[at + "function".len()..];
            let trimmed = rest.trim_start();
            trimmed.len() < rest.len()
                && trimmed.strip_prefix(name).is_some_and(|after| {
                    !after.starts_with(|c: char| c.is_alphanumeric() || c == '_' || c == '$')
                })
        })
    };
    let lines: Vec<&str> = text.lines().collect();
    lines
        .iter()
        .position(|line| line.contains("declare") && names(line))
        .or_else(|| lines.iter().position(|line| names(line)))
        .map(|index| index + 1)
}

#[cfg(test)]
mod tests {
    use super::{declare_line, warning};

    #[test]
    fn a_few_names_get_a_line_each() {
        let text = warning(&[("hostInc", "src/app.ts:3".into())]);
        assert_eq!(
            text,
            "warning: 'hostInc' is declared with 'declare function' but has no implementation for \
             --target web; it is looked up in globalThis.__ffiImports at run time and \
             throws a TypeError if the page does not provide it (src/app.ts:3)\n"
        );
    }

    #[test]
    fn more_than_three_names_are_one_list() {
        let declared: Vec<(&str, String)> = ["a", "b", "c", "d"]
            .iter()
            .map(|n| (*n, format!("x.ts:{n}")))
            .collect();
        let text = warning(&declared);
        assert!(
            text.starts_with("warning: 4 functions are declared"),
            "{text}"
        );
        assert_eq!(text.matches("warning:").count(), 1, "{text}");
        assert!(text.ends_with("  c (x.ts:c)\n  d (x.ts:d)\n"), "{text}");
    }

    #[test]
    fn the_declaration_line_is_the_declared_name() {
        let text = "// function hostInc is the page's\nfunction hostIncr() {}\n\
                    export declare function  hostInc(n: number): number;\n";
        assert_eq!(declare_line(text, "hostInc"), Some(3));
        let ambient = "declare global {\n  function onTick$(): void;\n}\n";
        assert_eq!(declare_line(ambient, "onTick$"), Some(2));
        assert_eq!(declare_line(ambient, "onTick"), None);
    }
}
