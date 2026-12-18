//! A default import binds the module's `default` export on the web target (#16589):
//! JSON modules and `export default <value>`. Expected output is Node's.

use super::run_web_modules;

/// The module `perry` synthesizes for a `.json` file
/// (`crates/perry/src/commands/compile/collect_modules/json_module.rs`).
fn json_module(raw: &str) -> String {
    let mut literal = String::from("\"");
    for c in raw.trim().chars() {
        match c {
            '\\' => literal.push_str("\\\\"),
            '"' => literal.push_str("\\\""),
            '\n' => literal.push_str("\\n"),
            _ => literal.push(c),
        }
    }
    literal.push('"');
    let path = "\"/app/data.json\"";
    format!(
        "function __perry_json_factory() {{ return JSON.parse({literal}); }}\n\
         const __perry_json_default = __perry_json_factory();\n\
         const __perry_json_module = {{ exports: __perry_json_default, __perry_cjs_record: true, id: {path}, path: \"/app\", filename: {path}, loaded: false, children: [], parent: undefined, paths: [\"/app/node_modules\"], require: undefined }};\n\
         __perry_register_path_module_partial({path}, __perry_json_module, __perry_json_factory);\n\
         __perry_register_path_module({path}, __perry_json_module);\n\
         export default __perry_json_default;\n"
    )
}

fn run_json(raw: &str, main: &str) -> String {
    run_web_modules(&[("data", &json_module(raw)), ("main", main)])
}

#[test]
fn a_default_imported_json_object_is_the_parsed_value() {
    assert_eq!(
        run_json(
            r#"{"groups":{"a":[1,2],"b":[3]}}"#,
            r#"
import data from "./data";
console.log("groups=" + Object.keys(data.groups).join(","));
console.log(data.groups.a.length, data.groups.b[0], JSON.stringify(data));
"#
        ),
        "groups=a,b\n2 3 {\"groups\":{\"a\":[1,2],\"b\":[3]}}"
    );
}

#[test]
fn json_strings_numbers_and_literals_round_trip() {
    assert_eq!(
        run_json(
            r#"{
  "s": "café \"q\" back\\slash\ttab\nline 雨",
  "n": [0, -7, 3.25, -0.5, 1e3, 2.5E-2, -1.5e+2],
  "lit": [true, false, null],
  "deep": {"x": {"y": [{"z": "end"}]}}
}"#,
            r#"
import data from "./data";
console.log(JSON.stringify(data.s), data.s.length);
console.log(data.n.join(" "), data.n.reduce((a: number, b: number) => a + b, 0));
console.log(data.lit[0], data.lit[1], data.lit[2], typeof data.lit[2]);
console.log(data.deep.x.y[0].z, Object.keys(data).join(","));
"#
        ),
        "\"café \\\"q\\\" back\\\\slash\\ttab\\nline 雨\" 30\n\
         0 -7 3.25 -0.5 1000 0.025 -150 845.775\n\
         true false null object\n\
         end s,n,lit,deep"
    );
}

#[test]
fn top_level_array_and_scalar_json_modules() {
    assert_eq!(
        run_json(
            r#"[1, "two", {"three": 3}]"#,
            r#"
import data from "./data";
console.log(Array.isArray(data), data.length, data[1], data[2].three);
"#
        ),
        "true 3 two 3"
    );
    assert_eq!(
        run_json(
            "-12.5",
            "import data from \"./data\";\nconsole.log(typeof data, data * 2);\n"
        ),
        "number -25"
    );
    assert_eq!(
        run_json(
            r#""just a string""#,
            "import data from \"./data\";\nconsole.log(typeof data, data.toUpperCase());\n"
        ),
        "string JUST A STRING"
    );
}

#[test]
fn two_importers_see_the_same_json_value() {
    assert_eq!(
        run_web_modules(&[
            ("data", &json_module(r#"{"count":1}"#)),
            (
                "other",
                "import data from \"./data\";\nexport function bump() { data.count++; return data; }\n"
            ),
            (
                "main",
                r#"
import data from "./data";
import { bump } from "./other";
const seen = bump();
console.log(seen === data, data.count);
"#
            ),
        ]),
        "true 2"
    );
}

#[test]
fn a_default_import_of_a_plain_module_value() {
    assert_eq!(
        run_web_modules(&[
            ("obj", "const o = { g: 1 };\nexport default o;\n"),
            (
                "call",
                "function make() { return [4, 5]; }\nexport default make();\n"
            ),
            (
                "main",
                r#"
import o from "./obj";
import list from "./call";
console.log(o.g, list.join("+"));
"#
            ),
        ]),
        "1 4+5"
    );
}
