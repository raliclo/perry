//! What package.json needs before an npm package with an addon may run.

use super::*;

/// The packages with an addon whose JavaScript loads it by a computed name, so
/// that no import edge leads the walk to a `.node` file, each with the
/// packages it requires. `{platform}` is the target's name in `@img/sharp-*`.
const COMPUTED_LOADERS: &[(&str, &[&str])] = &[
    (
        "@parcel/watcher",
        &["detect-libc", "is-extglob", "is-glob", "picomatch"],
    ),
    ("argon2", &["@phc/format", "node-gyp-build"]),
    ("bcrypt", &["node-gyp-build"]),
    ("better-sqlite3", &[]),
    (
        "sharp",
        &[
            "@img/colour",
            "@img/sharp-{platform}",
            "detect-libc",
            "semver",
        ],
    ),
];

fn computed_loader(package: &str) -> Option<&'static [&'static str]> {
    COMPUTED_LOADERS
        .iter()
        .find_map(|(name, requires)| (*name == package).then_some(*requires))
}

/// The package of the table that a platform package belongs to: `sharp` for
/// `@img/sharp-linux-x64`, whose name does not extend the one of `sharp`.
pub(super) fn computed_owner(payload: &str) -> Option<&'static str> {
    COMPUTED_LOADERS.iter().find_map(|(name, requires)| {
        (requires.iter())
            .filter_map(|required| required.strip_suffix("{platform}"))
            .any(|platform| payload.starts_with(platform))
            .then_some(*name)
    })
}

/// `package` and the packages that it requires on `target`.
pub(in crate::commands::compile) fn addon_packages(
    package: &str,
    target: Option<&str>,
) -> Vec<String> {
    let platform = crate::commands::compile::cjs_wrap::target_node_platform_and_arch(target)
        .map_or("<platform>-<arch>".to_string(), |(platform, arch)| {
            format!("{platform}-{arch}")
        });
    std::iter::once(package.to_string())
        .chain(
            (computed_loader(package).unwrap_or_default().iter())
                .map(|name| name.replace("{platform}", &platform)),
        )
        .collect()
}

/// The message with the package.json that lets `package` run, whose addon is in
/// `payload`. A list in `compilePackages` ends the default of compiling every
/// package, so the lines keep that default where it holds.
pub(super) fn lines_to_add(
    ctx: &ModuleWalk<'_>,
    package: &str,
    payload: &str,
    target: Option<&str>,
) -> String {
    let all = (ctx.config.package_wildcard).is_some_and(|wildcard| wildcard.is_universal());
    lines(package, payload, all, target)
}

fn lines(package: &str, payload: &str, all: bool, target: Option<&str>) -> String {
    let mut names = addon_packages(package, target);
    if payload != package && computed_owner(payload) != Some(package) {
        names.push(payload.to_string());
    }
    if all {
        names.insert(0, "*".to_string());
    }
    let compile = names
        .iter()
        .map(|name| format!("\"{name}\""))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "Perry runs an addon only if `perry.nativeAddons` in your package.json names its package. Add:\n\
         \n\
         \x20 \"perry\": {{\n\
         \x20   \"nativeAddons\": [\"{package}\"],\n\
         \x20   \"compilePackages\": [{compile}],\n\
         \x20   \"allow\": {{ \"compilePackages\": [{compile}] }}\n\
         \x20 }}\n\
         \n\
         An addon can do everything that your program can. See \
         https://docs.perryts.com/packages/native-addons.html"
    )
}

pub(in crate::commands::compile) fn refuse_target_without_addons(
    package: &str,
    target: Option<&str>,
) -> Result<()> {
    let target = target.unwrap_or("native");
    // WebAssembly links an addon only from archives that the project declares.
    if target == crate::commands::compile::web_target::WEB
        || target.starts_with("wasi")
        || target.starts_with("wasm32")
    {
        anyhow::bail!(
            "`{package}` uses a Node-API addon (a `.node` file), and a WebAssembly program, for the web or WASI, cannot load one. \
             With a WebAssembly build of the addon, see https://docs.perryts.com/platforms/wasi.html#node-api-addons"
        );
    }
    anyhow::ensure!(
        !host_config::native_addons_unsupported(target),
        "{}",
        host_config::native_addons_unavailable(package, target)
    );
    Ok(())
}

/// Refuse an import of a package from [`COMPUTED_LOADERS`] that the project did
/// not approve: compiled without its addon, it would throw when it loads. A
/// `require` that another package reaches only by a `try`, a condition or a call
/// may be optional, and keeps that throw.
pub(in super::super) fn refuse_unapproved_addon_package(
    ctx: &ModuleWalk<'_>,
    resolved: &std::path::Path,
    importer: &std::path::Path,
    target: Option<&str>,
) -> Result<()> {
    let Some(root) =
        nearest_package_root(resolved).filter(|root| path_is_inside_node_modules(root))
    else {
        return Ok(());
    };
    let Some(name) = package_name_from_package_json(&root) else {
        return Ok(());
    };
    if importer.starts_with(&root)
        || computed_loader(&name).is_none()
        || approved_owner_package(ctx, &root, &name).is_some()
        || (path_is_inside_node_modules(importer) && {
            let source = reads::read_to_string(importer)?;
            let deferred = crate::commands::compile::cjs_wrap::deferred_require_specs(&source);
            (deferred.iter()).any(|spec| {
                spec.split_at_checked(name.len())
                    .is_some_and(|(package, path)| {
                        package == name && (path.is_empty() || path.starts_with('/'))
                    })
            })
        })
    {
        return Ok(());
    }
    refuse_target_without_addons(&name, target)?;
    anyhow::bail!(
        "`{name}`, imported by {}, uses a Node native addon.\n{}",
        importer.display(),
        lines_to_add(ctx, &name, &name, target)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_name_the_package_what_it_requires_and_the_platform_of_the_target() {
        let argon2 = lines("argon2", "argon2", false, None);
        assert!(argon2.contains(r#""nativeAddons": ["argon2"]"#), "{argon2}");
        assert!(
            argon2.contains(r#""compilePackages": ["argon2", "@phc/format", "node-gyp-build"]"#),
            "{argon2}"
        );
        let sharp = lines(
            "sharp",
            "@img/sharp-win32-x64",
            true,
            Some("windows-x86_64"),
        );
        assert!(sharp.contains(r#""nativeAddons": ["sharp"]"#), "{sharp}");
        let list =
            r#"["*", "sharp", "@img/colour", "@img/sharp-win32-x64", "detect-libc", "semver"]"#;
        assert_eq!(sharp.matches(list).count(), 2, "{sharp}");
        let split = lines(
            "@napi-rs/snappy",
            "@napi-rs/snappy-linux-x64-gnu",
            false,
            None,
        );
        assert!(
            split.contains(
                r#""compilePackages": ["@napi-rs/snappy", "@napi-rs/snappy-linux-x64-gnu"]"#
            ),
            "{split}"
        );
        let other = lines("@napi-rs/snappy", "@napi-rs/snappy", false, None);
        assert!(
            other.contains(r#""compilePackages": ["@napi-rs/snappy"]"#),
            "{other}"
        );
    }

    #[test]
    fn a_platform_package_of_the_table_belongs_to_its_package() {
        assert_eq!(computed_owner("@img/sharp-linux-x64"), Some("sharp"));
        for other in [
            "@img/colour",
            "@img/sharp",
            "sharp",
            "@napi-rs/snappy-linux-x64-gnu",
        ] {
            assert_eq!(computed_owner(other), None, "{other}");
        }
    }

    /// The parity cases run each package with the lines of its package.json, so
    /// those lines are the proof of the table; the page shows the same ones.
    #[test]
    fn the_table_the_parity_cases_and_the_page_name_the_same_packages() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let page =
            std::fs::read_to_string(root.join("docs/src/packages/native-addons.md")).unwrap();
        for (package, requires) in COMPUTED_LOADERS {
            let folder = package.trim_start_matches('@').replace('/', "-");
            let case = root
                .join("tests/parity/npm")
                .join(folder)
                .join("package.json");
            let settings: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(case).unwrap()).unwrap();
            let listed = settings["perry"]["compilePackages"]
                .as_array()
                .unwrap()
                .iter();
            let mut listed: Vec<_> = listed
                .map(|name| match name.as_str().unwrap() {
                    name if name.starts_with("@img/sharp-") => "@img/sharp-{platform}",
                    name => name,
                })
                .collect();
            listed.dedup();
            let named: Vec<_> = [package].into_iter().chain(*requires).copied().collect();
            assert_eq!(listed, named);
            let row = (named
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(", "))
            .replace("{platform}", "darwin-arm64");
            assert!(page.contains(&format!("| `{package}` | {row} |")), "{row}");
        }
    }
}
