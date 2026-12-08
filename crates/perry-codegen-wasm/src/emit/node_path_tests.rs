//! `node:path` on the web target (`__nodePath` in `wasm_runtime.js`).

use super::run_web_source;

// The posix functions, the constants and `matchesGlob`, in a synchronous and in an
// async body. `resolve` and `relative` resolve against `process.cwd()`, which is `/`
// on the web target. Expected output is Node's with `/` as its working directory.
#[test]
fn posix_path_functions_answer_like_node() {
    assert_eq!(
        run_web_source(
            r#"
import * as path from "path";
function sync(): string {
  return [
    path.sep, path.delimiter,
    path.normalize("/a//b/../c/."), path.join("a", "", "../b/", "c"),
    path.resolve("/a", "b", "../c"), path.resolve("x/y", "/r", "z"), path.resolve("rel"),
    path.relative("/a/b/c", "/a/d"), path.relative("/a", "/a"),
    path.basename("/x/file.txt", ".txt"), path.basename("/x/dir/"), path.dirname("/x/y/"),
    path.extname("a/.bashrc"), path.extname("f.tar.gz"),
    path.isAbsolute("/a") + "", path.isAbsolute("a") + "",
    JSON.stringify(path.parse("/home/u/file.txt")), JSON.stringify(path.parse("./.env")),
    path.format({ dir: "/x", base: "y.js" }), path.format({ root: "/", name: "n", ext: "e" }),
    path.toNamespacedPath("/a/b"),
    path.matchesGlob("src/a/b.ts", "src/**/*.ts") + "", path.matchesGlob("x/.hidden", "x/*") + "",
    path.matchesGlob("README.md", "*.{md,txt}") + "", path.matchesGlob("f3", "f{1..3}") + "",
  ].join("|");
}
async function inAsync(): Promise<string> {
  return [path.sep, path.normalize("a/./b/.."), path.resolve("/a", "b"), path.relative("/a/b", "/c"),
    JSON.stringify(path.parse("/p/q.r")), path.format({ dir: "d", name: "n", ext: ".e" }),
    path.basename("/x/y.ts", ".ts"), path.isAbsolute("/q") + "", path.matchesGlob("a/b", "a/*") + ""].join("|");
}
console.log(sync());
inAsync().then((v) => console.log("async " + v));
"#
        ),
        concat!(
            r#"/|:|/a/c|b/c|/a/c|/r/z|/rel|../../d||file|dir|/x||.gz|true|false|"#,
            r#"{"root":"/","dir":"/home/u","base":"file.txt","ext":".txt","name":"file"}|"#,
            r#"{"root":"","dir":".","base":".env","ext":"","name":".env"}|/x/y.js|/n.e|/a/b|true|false|true|true"#,
            "\n",
            r#"async /|a|/a/b|../../c|{"root":"/","dir":"/p","base":"q.r","ext":".r","name":"q"}|d/n.e|y|true|true"#
        )
    );
}

// `path.win32`, in a synchronous and in an async body. Expected output is Node's.
#[test]
fn win32_path_functions_answer_like_node() {
    assert_eq!(
        run_web_source(
            r#"
import * as path from "path";
function sync(): string {
  return [
    path.win32.join("C:\\a", "b", "..\\c"), path.win32.dirname("C:\\a\\b.txt"), path.win32.basename("C:\\a\\b.txt"),
    path.win32.basename("C:\\a\\b.txt", ".txt"), path.win32.extname("C:\\a\\b.txt"),
    path.win32.isAbsolute("C:\\a") + "", path.win32.isAbsolute("C:a") + "",
    path.win32.normalize("C:\\a\\..\\b"), path.win32.normalize("\\\\server\\share\\x\\..\\y"),
    JSON.stringify(path.win32.parse("C:\\a\\b.txt")), path.win32.format({ dir: "C:\\x", base: "y.js" }),
    path.win32.relative("C:\\a\\b", "C:\\a\\c"), path.win32.relative("C:\\A\\b", "c:\\a\\B\\d"),
    path.win32.resolve("C:\\a"), path.win32.resolve("C:\\a", "b", "..\\c"), path.win32.resolve("C:\\a", "D:\\b"),
    path.win32.toNamespacedPath("C:\\a"), path.win32.toNamespacedPath("\\\\srv\\share\\f"),
    path.win32.matchesGlob("C:\\a\\b.ts", "C:\\a\\*.ts") + "", path.win32.matchesGlob("foo\\bar", "foo/*") + "",
  ].join("|");
}
async function inAsync(): Promise<string> {
  return [path.win32.join("C:\\a", "b"), path.win32.resolve("C:\\a", "b"),
    JSON.stringify(path.win32.parse("D:\\x\\y.z")), path.win32.matchesGlob("a\\b\\c", "a/**/c") + ""].join("|");
}
console.log(sync());
inAsync().then((v) => console.log("async " + v));
"#
        ),
        concat!(
            r#"C:\a\c|C:\a|b.txt|b|.txt|true|false|C:\b|\\server\share\y|"#,
            r#"{"root":"C:\\","dir":"C:\\a","base":"b.txt","ext":".txt","name":"b"}|C:\x\y.js|..\c|d|"#,
            r#"C:\a|C:\a\c|D:\b|\\?\C:\a|\\?\UNC\srv\share\f|true|true"#,
            "\n",
            r#"async C:\a\b|C:\a\b|{"root":"D:\\","dir":"D:\\x","base":"y.z","ext":".z","name":"y"}|true"#
        )
    );
}

// A non-string argument throws Node's ERR_INVALID_ARG_TYPE TypeError.
#[test]
fn path_rejects_a_non_string_argument_like_node() {
    assert_eq!(
        run_web_source(
            r#"
import * as path from "path";
for (const f of [() => path.join("a", 1 as any), () => path.format(null as any), () => path.matchesGlob("a", 5 as any)]) {
  try { f(); console.log("no throw"); } catch (e: any) { console.log(e.name + " " + e.code + " " + e.message); }
}
"#
        ),
        concat!(
            "TypeError ERR_INVALID_ARG_TYPE The \"path\" argument must be of type string. Received type number (1)\n",
            "TypeError ERR_INVALID_ARG_TYPE The \"pathObject\" argument must be of type object. Received null\n",
            "TypeError ERR_INVALID_ARG_TYPE The \"pattern\" argument must be of type string. Received type number (5)"
        )
    );
}

// The module and its sub-namespaces used as values: a local alias, `apply` / `call`, a
// spread call, identity, a default import, named imports used as values, and `join` with
// two arguments on a namespace value. Expected output is Node's.
#[test]
fn path_module_as_a_value_answers_like_node() {
    assert_eq!(
        run_web_source(
            r#"
import * as path from "path";
import def from "path";
import { join, win32 } from "path";
const w = path.win32;
const p = path.posix;
const args = ["/a", "b"];
console.log([w.join("C:\\a", "b"), p.join("a", "b"), typeof path.join, path.join.apply(null, ["a", "b"]), path.join.call(null, "x", "y"), path.join(...args), path.resolve(...args)].join("|"));
console.log([path.posix === path.posix.posix, path.win32 === def.win32, def.sep, def.basename("/q/r.s", ".s")].join("|"));
async function inAsync(): Promise<string> { const v = path.win32; return v.basename("C:\\x\\y.z") + "|" + path.dirname.apply(null, ["/m/n"]); }
inAsync().then((v) => console.log("async " + v));
const j = join;
console.log([j("a", "b"), join(...args), win32.sep, (w as any)["join"]("C:\\x", "y"), def.win32.join("p", "q")].join("|"));
"#
        ),
        concat!(
            r#"C:\a\b|a/b|function|a/b|x/y|/a/b|/a/b"#,
            "\n",
            r#"true|true|/|r"#,
            "\n",
            r#"a/b|/a/b|\|C:\x\y|p\q"#,
            "\n",
            "async y.z|/m"
        )
    );
}

// Review cases (#15325): minimatch's class-aware extglob arms, `//?/C:` drive roots,
// literal NUL-o text around braces, a nested negative extglob's continuation, UTF-16
// wildcard width, brace-expansion's limits, the pattern length check and a regular
// expression too large; n-ary `join`/`resolve` (one call over every operand, which run
// first); zero-argument `join()` on a namespace value; a path function as an array
// callback. Expected output is Node's.
#[test]
fn review_cases_answer_like_node() {
    assert_eq!(
        run_web_source(
            r#"
import * as path from "path";
let marked = 0;
const mark = (v: string) => { marked++; return v; };
const w = path.win32;
const glob = [
  path.matchesGlob("a|b", "@(a[|]b|c)"), path.matchesGlob("|", "@([|]|x)"),
  path.win32.matchesGlob("//?/C:/a.txt", "c:/*.txt"), path.matchesGlob("x\0oA", "x\0o{A,B}"),
  path.matchesGlob("wxb", "@(w!(x)|q)b"), path.matchesGlob("wyb", "@(w!(x)|q)b"),
  path.matchesGlob("\u{1F600}", "?"), path.matchesGlob("9223372036854775807", "{9223372036854775807..9223372036854775807}"),
  path.matchesGlob("99999", "{1..200000}"), path.matchesGlob("150000", "{1..200000}"), path.matchesGlob("@()", "@()"),
];
console.log(glob.join("|"));
console.log(JSON.stringify([path.join("", "", "/b"), path.win32.join("", "", "/b"), path.win32.resolve("C:/base", "D:tmp", "C:leaf"), path.join(), w.join()]));
console.log(path.resolve(1 as any, "x", mark("/ok")), marked);
console.log(["a/../b", "c/./d"].map(path.normalize).join(","));
let tooLong = "";
try { path.matchesGlob("a", "x".repeat(65537)); } catch (e: any) { tooLong = e.name + ": " + e.message; }
let tooLarge = "";
try { path.matchesGlob("bbb", "!(a)".repeat(16)); } catch (e: any) { tooLarge = e.name; }
console.log(tooLong, tooLarge);
async function inAsync(): Promise<string> {
  return JSON.stringify([path.join("", "", "/b"), path.win32.resolve("C:/base", "D:tmp", "C:leaf"), w.join()]);
}
inAsync().then((v) => console.log("async " + v));
"#
        ),
        concat!(
            "true|true|true|true|false|true|false|false|true|false|true\n",
            r#"["/b","\\b","C:\\base\\leaf",".","."]"#,
            "\n/ok 1\nb,c/d\nTypeError: pattern is too long SyntaxError\n",
            r#"async ["/b","C:\\base\\leaf","."]"#
        )
    );
}

// `import * as path` observed as an object is an ES module namespace: writes,
// redefinitions and deletions of its exports fail. Expected output is Node's.
#[test]
fn path_namespace_view_rejects_export_writes() {
    assert_eq!(
        super::run_web_source_then(
            "console.log(1);",
            r#"const ns = __memDispatch.path_namespace();
console.log([Reflect.set(ns, "sep", "!"), ns.sep, Reflect.deleteProperty(ns, "sep"),
  Reflect.defineProperty(ns, "sep", { value: "!" }), Object.isExtensible(ns), Object.isFrozen(ns),
  JSON.stringify(Object.getOwnPropertyDescriptor(ns, "sep")), Object.keys(ns).slice(0, 4).join(","),
  ns === __memDispatch.path_namespace(), ns.default === __memDispatch.path_module()].join("|"));"#
        ),
        concat!(
            "1\n",
            r#"false|/|false|false|false|false|{"value":"/","writable":true,"enumerable":true,"configurable":false}|_makeLong,basename,default,delimiter|true|true"#
        )
    );
}

// The driver compiles `import * as path from "node:path"` through a module named
// `native-esm-<hex of the specifier>.ts` that re-exports the builtin; these programs
// import such modules as the driver would, with a few of the builtin's exports.
fn run_through_native_esm_modules(entry: &str) -> String {
    let reexport = "import __perry_default from \"node:path\";\nexport default __perry_default;\n\
                    import { basename, join, sep } from \"node:path\";\nexport { basename, join, sep };\n";
    let posix = reexport.replace("\"node:path\"", "\"node:path/posix\"");
    super::run_web_modules(&[
        ("native-esm-70617468.ts", reexport),
        ("native-esm-706174682f706f736978.ts", posix.as_str()),
        ("main", entry),
    ])
}

// A namespace import of `node:path` used as an object is Node's namespace, in a
// synchronous and in an async body (#15325 review). Expected output is Node's.
#[test]
fn path_namespace_import_is_node_namespace() {
    assert_eq!(
        run_through_native_esm_modules(
            r#"
import * as path from "./native-esm-70617468";
const view = (ns: any) => [JSON.stringify(Object.getOwnPropertyDescriptor(ns, "sep")),
  Object.keys(ns).slice(0, 4).join(","), Reflect.set(ns, "sep", "!"), ns.sep].join("|");
console.log(view(path));
async function inAsync(): Promise<string> { return view(path); }
inAsync().then((v) => console.log("async " + v));
"#
        ),
        concat!(
            r#"{"value":"/","writable":true,"enumerable":true,"configurable":false}|_makeLong,basename,default,delimiter|false|/"#,
            "\n",
            r#"async {"value":"/","writable":true,"enumerable":true,"configurable":false}|_makeLong,basename,default,delimiter|false|/"#
        )
    );
}

// `node:path` and `node:path/posix` are two namespaces over one default export, as in
// Node (#15325 review).
#[test]
fn path_and_path_posix_are_two_namespaces() {
    assert_eq!(
        run_through_native_esm_modules(
            r#"
import * as path from "./native-esm-70617468";
import * as posix from "./native-esm-706174682f706f736978";
const a: any = path, b: any = posix;
console.log([a === b, a.default === b.default, a === path].join("|"));
"#
        ),
        "false|true|true"
    );
}

// An exception that leaves WASM (a path argument rejected in a synchronous function an
// async body calls) does not leave argument frames behind: after many caught failures a
// WASM function still calls a bridge (#15325 review).
#[test]
fn caught_path_errors_do_not_leak_the_argument_stack() {
    assert_eq!(
        run_web_source(
            r#"
import * as path from "path";
function bad(): string { return path.posix.join("a", 1 as any); }
function good(): string { return path.posix.join("x", "y"); }
async function run(): Promise<string> {
  let caught = 0;
  for (let i = 0; i < 6000; i++) {
    try { bad(); } catch (e: any) { if (e.code === "ERR_INVALID_ARG_TYPE") caught++; }
  }
  return caught + " " + good();
}
run().then((v) => console.log(v));
"#
        ),
        "6000 x/y"
    );
}

// A `path.win32` call evaluates every argument, in order, also those the method ignores,
// in a synchronous and in an async body (#15325 review). Expected output is Node's.
#[test]
fn win32_path_calls_evaluate_extra_arguments() {
    assert_eq!(
        run_web_source(
            r#"
import * as path from "path";
let marked = 0;
const mark = (): any => { marked++; return "x"; };
console.log(path.win32.normalize("C:/a", mark()), path.win32.basename("C:/a/b.txt", ".txt", mark()), marked);
async function inAsync(): Promise<string> {
  return path.win32.normalize("C:/b", mark()) + " " + marked;
}
inAsync().then((v) => console.log("async " + v));
"#
        ),
        "C:\\a b 2\nasync C:\\b 3"
    );
}

// Review cases (#15325, second round): an empty negative extglob consumes a character
// (`!()`, and one whose last arm ends empty), a negative extglob usurped by another, an
// extglob spanning its segment drops its empty arms, an unclosed extglob keeps the
// leading-dot guard, and win32 alternatives that fold to one pattern are matched once.
// Expected output is Node's.
#[test]
fn review_round_two_globs_answer_like_node() {
    assert_eq!(
        run_web_source(
            r#"
import * as path from "path";
const p = path.posix, w = path.win32;
console.log([
  p.matchesGlob("ax", "a!()?(x)"), p.matchesGlob("a", "a!()"), p.matchesGlob("a", "!(a|)"), p.matchesGlob("", "!(a!(b))"),
  p.matchesGlob("y", "!(!(x))"), p.matchesGlob("x", "!(!(x))"), p.matchesGlob("xay", "x!(!(a))y"), p.matchesGlob("xayy", "x!(!(a))y"),
  p.matchesGlob("", "@(|a)"), p.matchesGlob("a", "@(|a)"), p.matchesGlob("x/", "x/@(|a)"), p.matchesGlob("b", "b@(|a)"),
  p.matchesGlob("", "@(?(x))"), p.matchesGlob("@()", "!(!())"), p.matchesGlob("a.b", "!(*@())!()*b"),
  p.matchesGlob(".x(", "*("), p.matchesGlob("x(", "*("),
  w.matchesGlob("x.ts/../c:/b", "{C:/./b,C:/b}"), w.matchesGlob("x/../c:/b", "{C:/*,C:/b}"), w.matchesGlob("C:/b", "{C:/./b,C:/b}"),
].join("|"));
"#
        ),
        "true|false|true|false|false|true|false|true|false|true|false|true|false|true|false|false|true|false|false|true"
    );
}

// The ERR_INVALID_ARG_TYPE message reads the argument's `constructor` once (#15325
// review). Expected output is Node's.
#[test]
fn invalid_path_argument_reads_constructor_once() {
    assert_eq!(
        run_web_source(
            r#"
import * as path from "path";
let reads = 0;
const odd: any = { get constructor() { reads++; if (reads > 1) throw new Error("second read"); return { name: "Example" }; } };
try { path.normalize(odd); } catch (e: any) { console.log(e.code + " " + e.message + " " + reads); }
"#
        ),
        "ERR_INVALID_ARG_TYPE The \"path\" argument must be of type string. Received an instance of Example 1"
    );
}

// Redefining a namespace export with a descriptor that changes nothing succeeds, as on a
// module namespace object; anything else still fails (#15325 review). Expected output is
// Node's.
#[test]
fn path_namespace_accepts_unchanging_descriptors() {
    assert_eq!(
        super::run_web_source_then(
            "console.log(1);",
            r#"const ns = __memDispatch.path_namespace();
console.log([Reflect.defineProperty(ns, "sep", { value: ns.sep }), Reflect.defineProperty(ns, "sep", { value: "!" }),
  Reflect.defineProperty(ns, "sep", { writable: true }), Reflect.defineProperty(ns, "sep", { enumerable: true, configurable: false }),
  Reflect.defineProperty(ns, "sep", { configurable: true }), Reflect.defineProperty(ns, "sep", { writable: false }),
  Reflect.defineProperty(ns, "nope", {}), Reflect.defineProperty(ns, "sep", { get() {} }),
  Reflect.defineProperty(ns, Symbol.toStringTag, { value: "Module" }), Reflect.defineProperty(ns, Symbol.toStringTag, { value: "X" }),
  Reflect.defineProperty(ns, "sep", {}), ns.sep].join("|"));"#
        ),
        "1\ntrue|false|true|true|false|false|false|false|true|false|true|/"
    );
}
