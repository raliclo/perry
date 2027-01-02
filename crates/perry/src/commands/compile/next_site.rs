//! `perry compile --next PROJECT_DIR -o OUT_DIR`: one program from a finished
//! standalone build of Next.js.
//!
//! [`prepare`] checks the build, copies it to OUT_DIR, leaves out what a
//! production server never runs and points the arguments at the copy; the
//! compile that follows is the ordinary one. Everything that can refuse runs
//! before the first write, and nothing is ever written into PROJECT_DIR.

use std::collections::BTreeMap;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use perry_perex::tooling::Regex;
use serde_json::Value;

use super::collect_modules::{addon_packages, refuse_target_without_addons};
use super::{CompileArgs, FactsMode};

/// Versions whose compiled program was compared with Node.
const TESTED: &[&str] = &["16.4.6", "16.5.1", "16.5.3"];
const PROGRAM: &str = "server-perry";
/// Written last into OUT_DIR, so that it marks a complete copy.
const MARKER: &str = ".perry-next";
const DIST: &str = "node_modules/next/dist";
/// The library that Next.js makes its images with. It needs an addon.
const SHARP: &str = "sharp";
const JOBS: &str = "PERRY_MODULE_JOBS";
const UNIT_JOBS: &str = "PERRY_CODEGEN_UNIT_JOBS";

/// What a finished build is, as its own files say.
#[derive(Debug)]
struct Build {
    /// `.next/standalone`
    from: PathBuf,
    version: String,
    turbopack: bool,
    experimental_react: bool,
}

/// What OUT_DIR gets at one relative path.
#[derive(Debug, Hash, PartialEq)]
enum Item {
    Folder,
    File(PathBuf),
    Link(PathBuf),
    Text(String),
}

#[derive(Debug, Default)]
struct Copy {
    items: BTreeMap<PathBuf, Item>,
    left_out: Vec<PathBuf>,
}

/// Makes OUT_DIR ready and turns `args` into the compile of its server.
/// Returns OUT_DIR.
pub(super) fn prepare(args: &mut CompileArgs) -> Result<PathBuf> {
    let say = |text: String| {
        if !args.quiet {
            eprintln!("perry: {text}");
        }
    };
    let Some(out) = &args.output else {
        bail!("--next needs a folder for the program: perry compile --next PROJECT_DIR -o OUT_DIR");
    };
    ensure!(
        args.output_type == "executable",
        "--next builds a program; leave out --output-type"
    );
    let project = args
        .input
        .canonicalize()
        .with_context(|| format!("Cannot open the project {}", args.input.display()))?;
    let build = inspect(&project)?;
    let mut copy = plan_copy(&project, &build.from)?;
    let site_addon = image_addon(&build, &copy, args.target.as_deref())?;
    let stamp = stamp(&copy)?;
    copy.items.extend(lean(&build)?);
    let out = real_path(out)?;
    let fresh = out_folder_is_fresh(&out, &project, &stamp)?;

    say(format!(
        "Next.js {}, {} build{}",
        build.version,
        if build.turbopack {
            "Turbopack"
        } else {
            "webpack"
        },
        if build.experimental_react {
            ", experimental React"
        } else {
            ""
        }
    ));
    if !TESTED.contains(&build.version.as_str()) {
        say(format!(
            "warning: Perry is not tested with Next.js {} (tested: {}). Compare the program with `node server.js` before you use it.",
            build.version,
            TESTED.join(", ")
        ));
    }
    if let Some((addon, packages)) = &site_addon {
        say(format!(
            "allowing the addon of {addon}, which makes the images of Next.js, for this compile ({}). `perry.nativeAddons` in package.json decides instead if you set it.",
            packages.join(", ")
        ));
    }
    args.site_addon = site_addon;
    if !copy.left_out.is_empty() {
        let names: Vec<_> = copy
            .left_out
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        say(format!(
            "not copied: {}. Pass their values as environment variables when you start the program.",
            names.join(", ")
        ));
    }
    if fresh {
        write(&copy, &out)?;
        fs::write(out.join(MARKER), &stamp)
            .with_context(|| format!("Cannot write to {}", out.display()))?;
    } else {
        say(format!("{} already holds this build", out.display()));
    }
    let jobs = std::env::var(JOBS).unwrap_or_default();
    say(if jobs.is_empty() {
        format!(
            "compiling one module at a time, which needs the least memory; {JOBS}=4 is faster and needs more"
        )
    } else {
        format!("compiling with {JOBS}={jobs}")
    });
    say("after an interruption the same command goes on where it stopped".to_string());
    for name in [JOBS, UNIT_JOBS] {
        if std::env::var_os(name).is_none_or(|value| value.is_empty()) {
            unsafe { std::env::set_var(name, "1") };
        }
    }
    configure(args, &build, &out);
    super::resolve::keep_packages_within(&out);
    Ok(out)
}

/// How to start the finished program.
pub(super) fn tell_how_to_run(out: &Path) {
    eprintln!(
        "perry: start it with\n  cd '{}' && NODE_ENV=production PORT=3000 HOSTNAME=127.0.0.1 PERRY_GC_PROMOTE_IN_PLACE=0 ./{PROGRAM}",
        out.display()
    );
}

/// The options a Next.js server needs, below those the user gave.
fn configure(args: &mut CompileArgs, build: &Build, out: &Path) {
    args.input = out.join("server.js");
    args.output = Some(out.join(PROGRAM));
    let flag = |on: bool, value: &str| if on { value } else { "undefined" }.to_string();
    let defines = [
        ("NODE_ENV", "\"production\"".to_string()),
        ("NEXT_RUNTIME", "undefined".to_string()),
        (
            "__NEXT_EXPERIMENTAL_REACT",
            flag(build.experimental_react, "\"true\""),
        ),
        ("TURBOPACK", flag(build.turbopack, "\"1\"")),
    ];
    // The last definition of a name counts, so the user's come after these.
    args.define.splice(
        0..0,
        defines.map(|(name, value)| format!("process.env.{name}={value}")),
    );
    let facts_asked = args.speed.facts.is_some()
        || args.speed.facts_budget.is_some()
        || args.speed.facts_memory.is_some()
        || std::env::var_os("PERRY_FACTS_MODE").is_some_and(|mode| !mode.is_empty());
    if !facts_asked {
        args.speed.facts = Some(FactsMode::Off);
    }
    // `server.js` finds pages, static files and packages from `__dirname`: let
    // that be the folder of the program, so that OUT_DIR can be moved.
    if args.source_root.is_none() {
        args.source_root = Some(out.to_path_buf());
        args.source_root_target
            .get_or_insert_with(|| "@entry".to_string());
    }
    // A request that carries the name `__proto__` must not end the server.
    args.checks.allow_computed_proto_writes = true;
    args.no_auto_optimize = true;
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("Cannot read {}", path.display()))
}

fn read_json(path: &Path) -> Result<Value> {
    serde_json::from_str(&read(path)?).with_context(|| format!("Cannot read {}", path.display()))
}

fn matches(pattern: &str, text: &str) -> bool {
    Regex::new(pattern).expect("a valid pattern").is_match(text)
}

/// Reads what kind of build this is, and refuses one that cannot work.
fn inspect(project: &Path) -> Result<Build> {
    let next = project.join(".next");
    let from = next.join("standalone");
    let shown = project.display();
    let rebuild = format!("  cd '{shown}' && npx next build --turbopack    (or --webpack)");
    ensure!(
        from.join("server.js").is_file(),
        "{}/server.js is missing. Build the project as a standalone server first.\n\
         In next.config.js, with distDir left at its default:\n  \
         output: \"standalone\", outputFileTracingRoot: __dirname\nThen:\n{rebuild}",
        from.display()
    );
    let version = read_json(&from.join("node_modules/next/package.json"))?["version"]
        .as_str()
        .unwrap_or("of unknown version")
        .to_string();
    ensure!(
        version.starts_with("16."),
        "--next supports Next.js 16, and this build is of Next.js {version}. Upgrade and build again:\n  \
         cd '{shown}' && npm install next@{} && npx next build --turbopack    (or --webpack)",
        TESTED[TESTED.len() - 1]
    );
    let server = read(&from.join("server.js"))?;
    ensure!(
        matches(r#"NODE_ENV\s*=\s*['"]production['"]"#, &server)
            && !matches(r"\b(?:isDev|dev)\s*:\s*true\b", &server),
        "{}/server.js does not start a production server. Build it again:\n{rebuild}",
        from.display()
    );
    let config = read_json(&from.join(".next/required-server-files.json"))?["config"].take();
    let folder = config["distDir"].as_str().unwrap_or_default();
    ensure!(
        Path::new(folder)
            .components()
            .filter(|part| *part != Component::CurDir)
            .eq([Component::Normal(".next".as_ref())]),
        "distDir is {folder:?}, and Perry finds the server files only in .next. Take distDir out of next.config.js and build again:\n{rebuild}"
    );
    ensure!(
        read(&from.join(".next/BUILD_ID"))? == read(&next.join("BUILD_ID"))?,
        ".next and .next/standalone are of two different builds. Build again:\n{rebuild}"
    );
    ensure!(
        next.join("static").is_dir(),
        "{}/static is missing. Build again:\n{rebuild}",
        next.display()
    );
    let server = from.join(".next/server");
    let turbopack = ["chunks", "chunks/ssr"]
        .iter()
        .any(|dir| server.join(dir).join("[turbopack]_runtime.js").is_file());
    let webpack = server.join("webpack-runtime.js").is_file();
    ensure!(
        turbopack != webpack,
        "Cannot tell whether Turbopack or webpack made this build: {} in {}. Remove .next and build again:\n  \
         cd '{shown}' && rm -r .next && npx next build --turbopack    (or --webpack)",
        if webpack {
            "the runtimes of both are"
        } else {
            "no runtime is"
        },
        server.display()
    );
    let experimental_react = needs_experimental_react(&from, &version, &config)?;
    Ok(Build {
        from,
        version,
        turbopack,
        experimental_react,
    })
}

fn unexpected(file: &str, version: &str) -> String {
    format!(
        "{DIST}/{file} of Next.js {version} is not as Perry expects it, so nothing was changed. \
         Use a tested version ({}) and build again, for example: npm install next@{}",
        TESTED.join(", "),
        TESTED[TESTED.len() - 1]
    )
}

/// Next's own rule: one of the experimental options that its function names is on.
fn needs_experimental_react(from: &Path, version: &str, config: &Value) -> Result<bool> {
    const FILE: &str = "lib/needs-experimental-react.js";
    let text = read(&from.join(DIST).join(FILE))?;
    let rule = Regex::new(
        r"function needsExperimentalReact\(config\) \{\s*const \{ ([\w, ]+) \} = config\.experimental \|\| \{\};\s*return Boolean\(([\w| ]+)\);\s*\}",
    )
    .expect("a valid pattern");
    let names = rule.captures(&text).and_then(|found| {
        let names: Vec<&str> = found.get(1)?.as_str().split(", ").collect();
        (names.join(" || ") == found.get(2)?.as_str()).then_some(names)
    });
    let names = names.with_context(|| unexpected(FILE, version))?;
    Ok(names
        .iter()
        .any(|name| match &config["experimental"][*name] {
            Value::Null | Value::Bool(false) => false,
            Value::String(text) => !text.is_empty(),
            Value::Number(number) => number.as_f64() != Some(0.0),
            _ => true,
        }))
}

/// Replacements for Next's code that a production server never runs: the two
/// files of the development server throw when they are loaded, and the two
/// runtime selectors name the one runtime this build uses. A file that is not
/// the known one refuses the build before anything is written.
fn lean(build: &Build) -> Result<Vec<(PathBuf, Item)>> {
    let dist = build.from.join(DIST);
    let mut edits = Vec::new();
    let mut replace = |file: &str, known: &dyn Fn(&str) -> bool, text: String| {
        if !dist.join(file).exists() {
            return Ok(()); // file tracing left it out
        }
        ensure!(
            known(&read(&dist.join(file))?),
            unexpected(file, &build.version)
        );
        edits.push((Path::new(DIST).join(file), Item::Text(text)));
        Ok(())
    };
    for (file, declaration) in [
        (
            "server/lib/router-utils/setup-dev-bundler.js",
            "\nasync function setupDevBundler(opts) {\n",
        ),
        (
            "server/dev/next-dev-server.js",
            "\nclass DevServer extends _nextserver.default {\n",
        ),
    ] {
        let known = |text: &str| text.matches(declaration).count() == 1;
        replace(
            file,
            &known,
            format!(
                "\"use strict\"; throw Object.assign(new Error(\"next/dist/{file} is part of the development server, which was left out of this production build\"), {{ code: \"ERR_NEXT_DEV_LEFT_OUT\" }});\n"
            ),
        )?;
    }
    for (kind, selector) in [
        ("app-page", include_str!("next_site/app-page.selector.js")),
        ("pages", include_str!("next_site/pages.selector.js")),
    ] {
        let runtime = format!(
            "{kind}{}{}.runtime.prod.js",
            if build.turbopack { "-turbo" } else { "" },
            if kind == "app-page" && build.experimental_react {
                "-experimental"
            } else {
                ""
            }
        );
        if dist.join("compiled/next-server").join(&runtime).is_file() {
            replace(
                &format!("server/route-modules/{kind}/module.compiled.js"),
                // By lines: a checkout with autocrlf builds the selector in with CRLF.
                &|text| text.trim_end().lines().eq(selector.trim_end().lines()),
                format!(
                    "\"use strict\"; module.exports = require(\"next/dist/compiled/next-server/{runtime}\");\n"
                ),
            )?;
        }
    }
    Ok(edits)
}

/// The standalone folder with the two folders that Next leaves for the user to add.
fn plan_copy(project: &Path, from: &Path) -> Result<Copy> {
    let mut copy = Copy::default();
    for (source, below) in [
        (from.to_path_buf(), ""),
        (project.join(".next/static"), ".next/static"),
        (project.join("public"), "public"),
    ] {
        if source.exists() {
            plan_folder(&source, Path::new(below), &mut copy)?;
        }
    }
    copy.left_out.sort();
    copy.left_out.dedup();
    Ok(copy)
}

fn plan_folder(source: &Path, below: &Path, copy: &mut Copy) -> Result<()> {
    let root = source.canonicalize()?;
    let mut walk = walkdir::WalkDir::new(&root).into_iter();
    while let Some(entry) = walk.next() {
        let entry = entry.with_context(|| format!("Cannot read {}", source.display()))?;
        let to = below.join(entry.path().strip_prefix(&root)?);
        let kind = entry.file_type();
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if entry.depth() > 0 && name.starts_with(".env") {
            copy.left_out.push(to);
            if kind.is_dir() {
                walk.skip_current_dir();
            }
            continue;
        }
        let item = if kind.is_dir() {
            Item::Folder
        } else if kind.is_file() {
            Item::File(entry.path().to_path_buf())
        } else if kind.is_symlink() {
            Item::Link(link_within(entry.path(), &root)?)
        } else {
            bail!(
                "{} is neither a file nor a folder; remove it and run the command again",
                entry.path().display()
            );
        };
        copy.items.insert(to, item);
    }
    Ok(())
}

/// The target of a link that still works, inside the copy, after copying.
fn link_within(link: &Path, root: &Path) -> Result<PathBuf> {
    let target = fs::read_link(link)?;
    let stays = target.is_relative()
        && link
            .canonicalize()
            .is_ok_and(|real| real.starts_with(root) && real != root);
    ensure!(
        stays,
        "{} is a link to {}, which is broken, absolute or outside {}. Replace it with the file itself:\n  \
         rm '{0}' && cp -R FILE '{0}'",
        link.display(),
        target.display(),
        root.display()
    );
    Ok(target)
}

/// What `sharp` needs to run, when the build holds it with an addon and its
/// package.json leaves the choice to Perry. Any other addon is for the user to
/// allow. A target that runs no addon is refused.
fn image_addon(
    build: &Build,
    copy: &Copy,
    target: Option<&str>,
) -> Result<Option<(String, Vec<String>)>> {
    // The name of the package that a file of the copy is in, and the file.
    let in_package = |file: &Path| {
        let text = file.to_string_lossy().replace('\\', "/");
        let (_, inner) = text.rsplit_once("node_modules/")?;
        let at = if inner.starts_with('@') { 2 } else { 1 };
        let (end, _) = inner.match_indices('/').nth(at - 1)?;
        Some((inner[..end].to_string(), inner[end + 1..].to_string()))
    };
    let files: Vec<_> = copy.items.keys().filter_map(|to| in_package(to)).collect();
    let installed = (files.iter()).any(|(name, file)| name == SHARP && file == "package.json");
    let has_addon = (files.iter()).any(|(name, file)| {
        (name == SHARP || name.starts_with("@img/sharp-")) && file.ends_with(".node")
    });
    if !installed || !has_addon {
        return Ok(None);
    }
    let manifest = build.from.join("package.json");
    if manifest.is_file() {
        let perry = &read_json(&manifest)?["perry"];
        let chosen = [
            &perry["nativeAddons"],
            &perry["compilePackages"],
            &perry["allow"]["compilePackages"],
        ];
        if chosen.iter().any(|value| !value.is_null()) {
            return Ok(None);
        }
    }
    refuse_target_without_addons(SHARP, target)?;
    let packages = addon_packages(SHARP, target)
        .into_iter()
        .filter(|name| name == SHARP || name.starts_with("@img/sharp-"))
        .collect();
    Ok(Some((SHARP.to_string(), packages)))
}

/// Tells one build from another, by what the copy is made of.
fn stamp(copy: &Copy) -> Result<String> {
    let mut hash = DefaultHasher::new();
    for (to, item) in &copy.items {
        (to, item).hash(&mut hash);
        if let Item::File(from) = item {
            let data = fs::metadata(from)?;
            (data.len(), data.modified()?).hash(&mut hash);
        }
    }
    Ok(format!("{:016x}\n", hash.finish()))
}

/// `path` without links, also when its last folders do not exist yet.
fn real_path(path: &Path) -> Result<PathBuf> {
    let path = std::path::absolute(path)?;
    let mut missing = Vec::new();
    let mut there = path.as_path();
    while !there.exists() {
        let (Some(name), Some(parent)) = (there.file_name(), there.parent()) else {
            bail!("Cannot create {}", path.display());
        };
        missing.push(name);
        there = parent;
    }
    let mut real = there.canonicalize()?;
    real.extend(missing.iter().rev());
    Ok(real)
}

/// Whether OUT_DIR needs the copy; `false` when it holds the one of this build.
fn out_folder_is_fresh(out: &Path, project: &Path, stamp: &str) -> Result<bool> {
    ensure!(
        !out.starts_with(project),
        "{} is inside the project, which --next never changes. Choose a folder outside {}",
        out.display(),
        project.display()
    );
    if !out.exists() || (out.is_dir() && fs::read_dir(out)?.next().is_none()) {
        return Ok(true);
    }
    ensure!(
        fs::read_to_string(out.join(MARKER)).is_ok_and(|found| found == stamp),
        "{} is not empty and does not hold a complete copy of this build. Choose a new folder with -o",
        out.display()
    );
    Ok(false)
}

fn write(copy: &Copy, out: &Path) -> Result<()> {
    fs::create_dir_all(out).with_context(|| format!("Cannot create {}", out.display()))?;
    for (to, item) in &copy.items {
        let to = out.join(to);
        match item {
            Item::Folder => fs::create_dir_all(&to),
            Item::File(from) => fs::copy(from, &to).map(drop),
            Item::Link(target) => make_link(target, &to),
            Item::Text(text) => fs::write(&to, text),
        }
        .with_context(|| {
            format!(
                "Cannot write {}. The copy is not complete; use a new folder next time",
                to.display()
            )
        })?;
    }
    Ok(())
}

#[cfg(unix)]
fn make_link(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
fn make_link(target: &Path, link: &Path) -> std::io::Result<()> {
    if link.parent().is_some_and(|dir| dir.join(target).is_dir()) {
        std::os::windows::fs::symlink_dir(target, link)
    } else {
        std::os::windows::fs::symlink_file(target, link)
    }
}

#[cfg(test)]
mod tests;
