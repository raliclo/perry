//! perry/ui functions over the page's DOM (`perry_dispatch::PERRY_UI_WEB_ONLY`).

use super::{run_web_source_with_dom, run_web_ui_source_then, WIDGET_DOM};

#[test]
fn widgets_take_a_class_and_an_id_and_hand_out_their_element() {
    assert_eq!(
        run_web_ui_source_then(
            r#"
import { Text, widgetElement, widgetSetClass, widgetSetId } from "perry/ui";
const label = Text("hi");
widgetSetClass(label, "title big");
widgetSetId(label, "greeting");
const el: any = widgetElement(label);
console.log(el.className, el.id, el.textContent);
console.log(widgetElement(9999 as any) === undefined);
"#,
            "",
        ),
        "title big greeting hi\ntrue"
    );
}

// A canvas keeps the first context kind it hands out, so Canvas takes its 2D context
// only when it first draws, and a WebGL library can still claim the element.
#[test]
fn a_canvas_element_has_no_context_until_the_widget_draws() {
    let dom = format!(
        "{WIDGET_DOM}{}",
        r#"FakeElement.prototype.getContext = function (kind) { (this.kinds ??= []).push(kind); return {fillRect() {}}; };"#
    );
    assert_eq!(
        run_web_source_with_dom(
            r#"
import { Canvas, widgetElement } from "perry/ui";
const gl: any = widgetElement(Canvas(64, 32));
console.log(gl.tagName, gl.width, gl.height, gl.kinds === undefined);
gl.getContext("webgl2");
console.log(gl.kinds.join());
const drawn = Canvas(8, 8);
drawn.fillRect(0, 0, 8, 8);
drawn.fillRect(0, 0, 4, 4);
console.log((widgetElement(drawn) as any).kinds.join());
"#,
            &dom,
            "",
        ),
        "CANVAS 64 32 true\nwebgl2\n2d"
    );
}

// The element the program made and the one the widget tree mounts are one object, so a
// library holding either sees the other's changes.
#[test]
fn host_view_mounts_a_given_element_or_a_new_one_by_tag() {
    assert_eq!(
        run_web_ui_source_then(
            r#"
import { HostView, Text, VStack, widgetElement } from "perry/ui";
const raw: any = (globalThis as any).document.createElement("section");
raw.textContent = "raw";
const given = HostView(raw);
console.log(widgetElement(given) === raw);
const made = HostView("div");
const madeEl: any = widgetElement(made);
madeEl.textContent = "made";
const stack: any = widgetElement(VStack(4, [Text("a"), given, made]));
console.log(stack.children.length, stack.children[1] === raw, stack.children[2].tagName, stack.textContent);
try { HostView(42); } catch (e: any) { console.log(e.message); }
"#,
            "",
        ),
        "true\n3 true DIV arawmade\nHostView needs a DOM element or a tag name"
    );
}

// Only the bridge functions a program calls are interned in the module's strings.
#[test]
fn dom_interop_names_reach_the_module_only_when_used() {
    let out = run_web_ui_source_then(
        r#"
import { Text, widgetSetId } from "perry/ui";
widgetSetId(Text("x"), "y");
"#,
        r#"console.log(stringTable.includes("perry_ui_widget_set_id"), stringTable.includes("perry_ui_hostview_create"));"#,
    );
    assert_eq!(out, "true false");
}
