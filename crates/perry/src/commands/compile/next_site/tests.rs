use super::*;

const SERVER: &str =
    "process.env.NODE_ENV = 'production'\nstartServer({\n  dir,\n  isDev: false,\n})\n";
const RULE: &str = "function needsExperimentalReact(config) {\n    const { taint, viewTransition } = config.experimental || {};\n    return Boolean(taint || viewTransition);\n}\n";
const SELECTOR: &str = "server/route-modules/app-page/module.compiled.js";
const DEV_SERVER: &str = "server/dev/next-dev-server.js";

struct Project {
    dir: tempfile::TempDir,
}

impl Project {
    /// A webpack build with every file that `--next` looks at.
    fn new() -> Self {
        let project = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        project.put(".next/BUILD_ID", "one");
        project.put(".next/static/one/a.js", "a");
        project.put("public/logo.svg", "logo");
        project.put_in("server.js", SERVER);
        project.put_in(".next/BUILD_ID", "one");
        project.put_in(".next/server/webpack-runtime.js", "");
        project.configure(r#"{"distDir":"./.next","experimental":{"taint":false}}"#);
        project.next_version("16.4.6");
        project.put_dist("lib/needs-experimental-react.js", RULE);
        project.put_dist(SELECTOR, include_str!("app-page.selector.js"));
        project.put_dist(
            DEV_SERVER,
            "a;\nclass DevServer extends _nextserver.default {\n}\n",
        );
        for name in ["app-page", "app-page-turbo", "app-page-turbo-experimental"] {
            project.put_dist(
                &format!("compiled/next-server/{name}.runtime.prod.js"),
                name,
            );
        }
        project
    }

    fn root(&self) -> PathBuf {
        self.dir.path().join("site").canonicalize().unwrap()
    }

    fn put(&self, file: &str, text: &str) {
        let path = self.dir.path().join("site").join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn put_in(&self, file: &str, text: &str) {
        self.put(&format!(".next/standalone/{file}"), text);
    }

    fn put_dist(&self, file: &str, text: &str) {
        self.put_in(&format!("{DIST}/{file}"), text);
    }

    fn next_version(&self, version: &str) {
        self.put_in(
            "node_modules/next/package.json",
            &format!(r#"{{"version":"{version}"}}"#),
        );
    }

    fn configure(&self, config: &str) {
        self.put_in(
            ".next/required-server-files.json",
            &format!(r#"{{"config":{config}}}"#),
        );
    }

    fn remove(&self, file: &str) {
        let path = self.root().join(file);
        if path.is_dir() {
            fs::remove_dir_all(path).unwrap();
        } else {
            fs::remove_file(path).unwrap();
        }
    }

    fn out(&self) -> PathBuf {
        self.dir.path().canonicalize().unwrap().join("out")
    }

    fn args(&self, more: &[&str]) -> CompileArgs {
        use clap::FromArgMatches;
        let (site, out) = (self.root(), self.out());
        let own = ["compile", "--next", site.to_str().unwrap(), "-o"];
        let line = own.into_iter().chain([out.to_str().unwrap()]);
        let command = <CompileArgs as clap::Args>::augment_args(clap::Command::new("compile"));
        let found = command.get_matches_from(line.chain(more.iter().copied()));
        let mut args = CompileArgs::from_arg_matches(&found).unwrap();
        args.quiet = true;
        args
    }

    /// The message of the refusal; nothing may be written before it.
    #[track_caller]
    fn refusal(&self) -> String {
        let error = prepare(&mut self.args(&[])).expect_err("must refuse");
        assert!(!self.out().exists(), "OUT_DIR was made before the refusal");
        format!("{error:#}")
    }
}

#[track_caller]
fn has(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "no {part:?} in: {text}");
    }
}

fn env_without_choices() -> crate::test_env_lock::EnvGuard {
    let guard = crate::test_env_lock::env_lock();
    for name in [JOBS, UNIT_JOBS, "PERRY_FACTS_MODE"] {
        unsafe { std::env::remove_var(name) };
    }
    guard
}

#[test]
fn a_build_becomes_a_lean_copy_and_an_ordinary_compile() {
    let _env = env_without_choices();
    let project = Project::new();
    let mut args = project.args(&["--define", "process.env.TURBOPACK=\"mine\""]);
    let out = prepare(&mut args).unwrap();
    assert_eq!(out, project.out());
    assert_eq!(args.input, out.join("server.js"));
    assert_eq!(args.output, Some(out.join("server-perry")));
    assert!(args.checks.allow_computed_proto_writes && args.speed.facts == Some(FactsMode::Off));
    assert_eq!(args.define[0], "process.env.NODE_ENV=\"production\"");
    assert_eq!(args.define[3], "process.env.TURBOPACK=undefined");
    assert_eq!(args.define[4], "process.env.TURBOPACK=\"mine\"");
    assert_eq!(std::env::var(JOBS).as_deref(), Ok("1"));

    let read = |file: &str| fs::read_to_string(out.join(file)).unwrap();
    assert_eq!(read(".next/static/one/a.js"), "a");
    assert_eq!(read("public/logo.svg"), "logo");
    has(
        &read(&format!("{DIST}/{DEV_SERVER}")),
        &["ERR_NEXT_DEV_LEFT_OUT"],
    );
    has(
        &read(&format!("{DIST}/{SELECTOR}")),
        &["next-server/app-page.runtime.prod.js\")"],
    );
    // The project keeps its own files.
    let kept = project.root().join(".next/standalone").join(DIST);
    has(
        &fs::read_to_string(kept.join(DEV_SERVER)).unwrap(),
        &["class DevServer"],
    );
}

#[test]
fn choices_of_the_user_win() {
    let _env = env_without_choices();
    let project = Project::new();
    unsafe { std::env::set_var(JOBS, "3") };
    let mut args = project.args(&["--facts", "production"]);
    prepare(&mut args).unwrap();
    assert!(args.speed.facts == Some(FactsMode::Production));
    assert_eq!(std::env::var(JOBS).as_deref(), Ok("3"));

    let mut args = project.args(&["--facts-memory", "4"]);
    prepare(&mut args).unwrap();
    assert!(args.speed.facts.is_none());
}

#[test]
fn the_same_command_goes_on_and_another_build_is_refused() {
    let _env = env_without_choices();
    let project = Project::new();
    prepare(&mut project.args(&[])).unwrap();
    fs::write(project.out().join("server-perry"), "partly done").unwrap();
    prepare(&mut project.args(&[])).unwrap();
    assert!(project.out().join("server-perry").exists());

    project.put_in(".next/server/app/page.js", "new");
    let error = prepare(&mut project.args(&[])).unwrap_err().to_string();
    has(&error, &["is not empty", "-o"]);
}

#[test]
fn env_files_stay_behind_and_are_named() {
    let project = Project::new();
    project.put_in(".env", "SECRET=1");
    project.put_in(".env.production", "SECRET=1");
    project.put("public/.env.local", "SECRET=1");
    let root = project.root();
    let copy = plan_copy(&root, &root.join(".next/standalone")).unwrap();
    let names = [".env", ".env.production", "public/.env.local"];
    assert_eq!(copy.left_out, names.map(PathBuf::from));
    assert!(
        names
            .iter()
            .all(|name| !copy.items.contains_key(Path::new(name)))
    );
}

#[cfg(unix)]
#[test]
fn links_stay_inside_or_are_refused() {
    use std::os::unix::fs::symlink;
    let project = Project::new();
    let link = project.root().join(".next/standalone/link");
    symlink("node_modules/next/package.json", &link).unwrap();
    let root = project.root();
    let copy = plan_copy(&root, &root.join(".next/standalone")).unwrap();
    let kept = Item::Link("node_modules/next/package.json".into());
    assert_eq!(copy.items[Path::new("link")], kept);
    let absolute = root.join(".next/standalone/server.js");
    for target in [Path::new("../../public"), Path::new("nowhere"), &absolute] {
        fs::remove_file(&link).unwrap();
        symlink(target, &link).unwrap();
        has(&project.refusal(), &["is a link to", "standalone/link"]);
    }
}

#[test]
fn no_standalone_folder() {
    let project = Project::new();
    project.remove(".next/standalone");
    has(
        &project.refusal(),
        &["output: \"standalone\"", "npx next build --turbopack"],
    );
}

#[test]
fn another_major_version() {
    let project = Project::new();
    for version in ["15.5.29", "17.0.0", "160.0.0"] {
        project.next_version(version);
        has(&project.refusal(), &[version, "npm install next@16.5.3"]);
    }
}

#[test]
fn an_untested_16_goes_on() {
    let project = Project::new();
    project.next_version("16.9.0");
    assert_eq!(inspect(&project.root()).unwrap().version, "16.9.0");
}

#[test]
fn a_development_server() {
    let project = Project::new();
    for server in [
        SERVER.replace("isDev: false", "isDev: true"),
        SERVER.replace("production", "development"),
    ] {
        project.put_in("server.js", &server);
        has(&project.refusal(), &["does not start a production server"]);
    }
}

#[test]
fn another_dist_dir() {
    let project = Project::new();
    project.configure(r#"{"distDir":"build"}"#);
    has(&project.refusal(), &["distDir is \"build\"", "next build"]);
}

#[test]
fn a_standalone_folder_of_another_build() {
    let project = Project::new();
    project.put(".next/BUILD_ID", "two");
    has(&project.refusal(), &["two different builds", "next build"]);
}

#[test]
fn no_static_folder() {
    let project = Project::new();
    project.remove(".next/static");
    has(&project.refusal(), &["static is missing", "next build"]);
}

#[test]
fn a_bundler_that_cannot_be_told() {
    let project = Project::new();
    project.put_in(".next/server/chunks/ssr/[turbopack]_runtime.js", "");
    has(&project.refusal(), &["the runtimes of both"]);
    project.remove(".next/standalone/.next/server");
    has(&project.refusal(), &["no runtime is"]);
}

#[test]
fn code_of_next_that_is_not_the_known_one() {
    for file in ["lib/needs-experimental-react.js", SELECTOR, DEV_SERVER] {
        let project = Project::new();
        project.put_dist(file, "something else");
        has(&project.refusal(), &[file, "npm install next@"]);
    }
}

/// On Windows the selector compiled into Perry and the one that npm unpacked
/// can end their lines differently.
#[test]
fn a_selector_with_other_line_ends() {
    let selector = include_str!("app-page.selector.js").replace('\r', "");
    for text in [selector.replace('\n', "\r\n"), selector] {
        let project = Project::new();
        project.put_dist(SELECTOR, &text);
        let edits = lean(&inspect(&project.root()).unwrap()).unwrap();
        let file = Path::new(DIST).join(SELECTOR);
        assert!(edits.iter().any(|(to, _)| *to == file));
    }
}

#[test]
fn an_out_folder_inside_the_project_or_in_use() {
    let project = Project::new();
    let mut args = project.args(&[]);
    args.output = Some(project.root().join("sub/out"));
    let error = prepare(&mut args).unwrap_err().to_string();
    has(&error, &["is inside the project"]);
    assert!(!project.root().join("sub").exists());

    fs::create_dir(project.out()).unwrap();
    fs::write(project.out().join("mine"), "").unwrap();
    let error = prepare(&mut project.args(&[])).unwrap_err().to_string();
    has(&error, &["is not empty"]);

    let mut args = project.args(&[]);
    args.output = None;
    let error = prepare(&mut args).unwrap_err().to_string();
    has(&error, &["-o OUT_DIR"]);
    let mut args = project.args(&["--output-type", "dylib"]);
    let error = prepare(&mut args).unwrap_err().to_string();
    has(&error, &["--output-type"]);
}

#[test]
fn the_runtime_follows_the_bundler_and_the_react_channel() {
    let project = Project::new();
    project.remove(".next/standalone/.next/server/webpack-runtime.js");
    project.put_in(".next/server/chunks/[turbopack]_runtime.js", "");
    project.configure(r#"{"distDir":".next","experimental":{"viewTransition":true}}"#);
    let build = inspect(&project.root()).unwrap();
    assert!(build.turbopack && build.experimental_react);
    let edits = lean(&build).unwrap();
    let (_, Item::Text(text)) = &edits[1] else {
        panic!("{edits:?}")
    };
    has(text, &["app-page-turbo-experimental.runtime.prod.js"]);
}

impl Project {
    /// A build that holds `sharp` with the addon of Linux.
    fn with_sharp() -> Self {
        let project = Self::new();
        project.put_in("package.json", r#"{"name":"site"}"#);
        project.put_in("node_modules/sharp/package.json", r#"{"name":"sharp"}"#);
        project.put_in(
            "node_modules/@img/sharp-linux-x64/package.json",
            r#"{"name":"@img/sharp-linux-x64"}"#,
        );
        project.put_in("node_modules/@img/sharp-linux-x64/lib/sharp.node", "");
        project
    }

    fn addon(&self, target: &str) -> Result<Option<(String, Vec<String>)>> {
        let mut args = self.args(&["--target", target]);
        prepare(&mut args).map(|_| args.site_addon)
    }
}

#[test]
fn sharp_of_the_build_may_run_and_every_other_package_still_compiles() {
    use crate::commands::compile::{CompilationContext, host_config};
    let _env = env_without_choices();
    let project = Project::with_sharp();
    let mut args = project.args(&["--target", "linux-x86_64"]);
    let out = prepare(&mut args).unwrap();
    let packages = ["sharp", "@img/sharp-linux-x64"].map(String::from);
    assert_eq!(
        args.site_addon,
        Some(("sharp".to_string(), packages.to_vec()))
    );
    for place in [project.root().join(".next/standalone"), out.clone()] {
        let manifest = fs::read_to_string(place.join("package.json")).unwrap();
        assert_eq!(manifest, r#"{"name":"site"}"#);
    }

    let mut ctx = CompilationContext::new(out.clone());
    host_config::apply_pkg_and_toml_config(&args, &out, &mut ctx, crate::OutputFormat::Json)
        .unwrap();
    assert!(ctx.native_addon_packages.iter().eq(["sharp"]));
    for name in ["sharp", "@img/sharp-linux-x64", "next"] {
        assert!(ctx.compile_packages.contains(name), "{name}");
    }
    assert_eq!(ctx.allow_compile_packages, ["*"]);
}

/// pnpm keeps the packages in a folder of their own.
#[test]
fn sharp_is_found_below_another_node_modules() {
    let _env = env_without_choices();
    let project = Project::new();
    let store = "node_modules/.pnpm/sharp@0.35.6/node_modules";
    project.put_in(&format!("{store}/sharp/package.json"), "{}");
    project.put_in(&format!("{store}/@img/sharp-win32-x64/lib/sharp.node"), "");
    let (_, packages) = project.addon("windows-x86_64").unwrap().unwrap();
    assert_eq!(packages, ["sharp", "@img/sharp-win32-x64"]);
}

#[test]
fn settings_of_the_user_about_addons_win_over_the_ones_for_sharp() {
    let _env = env_without_choices();
    for perry in [
        r#"{"nativeAddons":[]}"#,
        r#"{"nativeAddons":["argon2"]}"#,
        r#"{"compilePackages":["next"]}"#,
        r#"{"allow":{"compilePackages":["next"]}}"#,
    ] {
        let project = Project::with_sharp();
        project.put_in("package.json", &format!(r#"{{"perry":{perry}}}"#));
        assert_eq!(project.addon("linux-x86_64").unwrap(), None, "{perry}");
    }
    let project = Project::with_sharp();
    project.put_in("package.json", r#"{"perry":{"define":{}}}"#);
    assert!(project.addon("linux-x86_64").unwrap().is_some());
}

#[test]
fn no_other_addon_is_allowed() {
    let _env = env_without_choices();
    let project = Project::new();
    project.put_in("node_modules/argon2/package.json", "{}");
    project.put_in("node_modules/argon2/prebuilds/argon2.node", "");
    // `sharp` that cannot run, because its addon was left out.
    project.put_in("node_modules/sharp/package.json", "{}");
    assert_eq!(project.addon("linux-x86_64").unwrap(), None);
}

#[test]
fn a_static_program_cannot_load_sharp() {
    let project = Project::with_sharp();
    for target in ["linux-musl", "linux-x86_64-musl", "linux-aarch64-musl"] {
        let error = project.addon(target).unwrap_err().to_string();
        has(
            &error,
            &["`sharp` uses a Node-API addon", target, "cannot load one"],
        );
        assert!(
            !project.out().exists(),
            "OUT_DIR was made before the refusal"
        );
    }
}
