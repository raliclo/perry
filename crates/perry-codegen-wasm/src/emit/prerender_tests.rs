//! A page whose root holds a prerendered snapshot (`data-perry-prerendered`). When its nodes
//! carry the `data-perry-id` numbers `--prerender` writes, the live UI adopts them; otherwise,
//! or when the live tree differs, it replaces them. Either way it takes over what the reader
//! did to the snapshot before boot.

use super::{lower_web_modules, run_web_source_with_dom};

/// A DOM tree that models what the swap reads and writes: node lists, attributes, control
/// values with their defaults, focus, text selection, scroll, and bubbling-free events.
/// Detaching a node, moving it included, drops its focus, selection and scroll, as it does in
/// a browser, and counts in `detached`.
/// `snapshot(...)` fills the root that the program's `App` replaces.
const PAGE_DOM: &str = r##"
let detached = 0;
const detach = n => {
  if (!n.parentNode) return;
  detached++;
  n.parentNode.childNodes.splice(n.parentNode.childNodes.indexOf(n), 1); n.parentNode = null;
  const all = m => [m, ...m.childNodes.flatMap(all)];
  for (const d of all(n)) {
    d.scrollTop = d.scrollLeft = 0; d.selectionStart &&= 0;
    if (document.activeElement === d) document.activeElement = document.body;
    if (selection.anchorNode === d || selection.focusNode === d) selection.anchorNode = null;
  }
};
class Text { constructor(data) { this.nodeType = 3; this.nodeName = "#text"; this.data = data; this.childNodes = []; this.parentNode = null; }
  get textContent() { return this.data; }
  cloneNode() { return new Text(this.data); } }
class El {
  constructor(tag) {
    this.nodeType = 1; this.nodeName = this.tagName = tag.toUpperCase(); this.childNodes = []; this.parentNode = null; this.attrs = {}; this.style = {}; this.listeners = {}; this.scrollTop = 0; this.scrollLeft = 0;
    if (tag === "input") { this.checked = false; this._value = undefined; }
    if (tag === "select") this.selectedIndex = -1;
  }
  get children() { return this.childNodes.filter(c => c.nodeType === 1); }
  get attributes() { return Object.entries(this.attrs).map(([name, value]) => ({ name, value })); }
  getAttribute(n) { return Object.hasOwn(this.attrs, n) ? this.attrs[n] : null; }
  setAttribute(n, v) { this.attrs[n] = String(v); if (n === "checked") this.checked = true; }
  hasAttribute(n) { return Object.hasOwn(this.attrs, n); }
  removeAttribute(n) { delete this.attrs[n]; }
  get type() { return this.attrs.type ?? ""; } set type(v) { this.attrs.type = v; }
  get placeholder() { return this.attrs.placeholder ?? ""; } set placeholder(v) { this.attrs.placeholder = v; }
  get value() {
    if (this._value !== undefined) return this._value;
    return this.nodeName === "TEXTAREA" ? this.textContent : this.attrs.value ?? (this.type === "range" ? "50" : "");
  }
  set value(v) { if (this.value === String(v)) return; this._value = String(v); this.selectionStart = this.selectionEnd = this._value.length; this.selectionDirection = "none"; }
  appendChild(c) {
    if (this.nodeName === "SELECT" && this.childNodes.length === 0) this.selectedIndex = 0;
    detach(c); c.parentNode = this; this.childNodes.push(c); return c;
  }
  replaceChildren() { for (const c of [...this.childNodes]) detach(c); }
  remove() { detach(this); }
  get firstChild() { return this.childNodes[0] ?? null; }
  cloneNode(deep) {
    const copy = new El(this.nodeName.toLowerCase());
    Object.assign(copy.attrs, this.attrs);
    if (deep) for (const c of this.childNodes) copy.appendChild(c.cloneNode(true));
    return copy;
  }
  descendants() { return this.childNodes.flatMap(c => c.nodeType === 1 ? [c, ...c.descendants()] : []); }
  contains(n) { for (; n; n = n.parentNode) if (n === this) return true; return false; }
  matchesAny(s) { return s === "*" || (s === "[data-perry-id]" ? this.hasAttribute("data-perry-id") : s.toUpperCase().split(",").includes(this.nodeName)); }
  querySelectorAll(s) { return this.descendants().filter(e => e.matchesAny(s)); }
  querySelector(s) { return this.querySelectorAll(s)[0] ?? null; }
  get textContent() { return this.childNodes.map(c => c.textContent).join(""); }
  set textContent(v) { for (const c of this.childNodes) c.parentNode = null; this.childNodes = []; if (v !== "") this.appendChild(new Text(String(v))); }
  get innerHTML() { return this; }
  set innerHTML(from) { if (from === "") for (const c of [...this.childNodes]) detach(c); this.childNodes = from === "" ? [] : [...from.childNodes]; if (this.nodeName === "SELECT") this.selectedIndex = this.childNodes.length ? 0 : -1; }
  addEventListener(t, f) { (this.listeners[t] ??= []).push(f); }
  dispatchEvent(e) { for (const f of this.listeners[e.type] ?? []) f(e); }
  focus() { document.activeElement = this; for (const f of this.listeners.focus ?? []) f({}); }
  setSelectionRange(s, e, d) { this.selectionStart = s; this.selectionEnd = e; this.selectionDirection = d; }
}
const selection = { anchorNode: null, get isCollapsed() { return this.anchorNode === this.focusNode && this.anchorOffset === this.focusOffset; },
  setBaseAndExtent(a, ao, f, fo) {
    for (const [n, o] of [[a, ao], [f, fo]]) if (o > (n.data ?? n.childNodes).length) throw new DOMException("offset", "IndexSizeError");
    this.anchorNode = a; this.anchorOffset = ao; this.focusNode = f; this.focusOffset = fo;
  } };
globalThis.getSelection = () => selection;
const root = new El("div"); root.id = "perry-root"; root.setAttribute("data-perry-prerendered", "");
globalThis.document = { createElement: tag => new El(tag), getElementById: id => (id === "perry-root" ? root : null), head: new El("head"), body: new El("body") };
document.activeElement = document.body;
const h = (tag, attrs, ...kids) => {
  const el = new El(tag);
  for (const [n, v] of Object.entries(attrs)) el.setAttribute(n, v);
  for (const k of kids) el.appendChild(typeof k === "string" ? new Text(k) : k);
  return el;
};
const text = t => h("span", {}, t);
const field = placeholder => h("input", { type: "text", placeholder });
const toggle = t => h("label", {}, h("input", { type: "checkbox" }), text(t));
const snapshot = (...kids) => root.appendChild(h("div", {}, ...kids));
// `el` numbered as the program's `n`-th creation, as `--prerender` writes it.
const at = (n, el) => { el.setAttribute("data-perry-id", n); return el; };
const controls = () => root.querySelectorAll("input,textarea,select");
"##;

fn run_prerendered(source: &str, before_boot: &str, after_boot: &str) -> String {
    run_web_source_with_dom(source, &format!("{PAGE_DOM}{before_boot}"), after_boot)
}

const FORM: &str = r#"
import { App, Text, TextField, Toggle, VStack } from "perry/ui";
App({ title: "t", width: 320, height: 240, body: VStack(4, [
  Text("Name"),
  TextField("name", (s: string) => { console.log("typed", s, after); }),
  Toggle("agree", (on: boolean) => { console.log("agree", on); }),
]) });
const after = "declared after App";
"#;

#[test]
fn app_replaces_a_prerendered_root_with_the_live_ui() {
    assert_eq!(
        run_prerendered(
            r#"
import { App, Text, VStack } from "perry/ui";
App({ title: "t", width: 320, height: 240, body: VStack(4, [Text("live")]) });
"#,
            r#"snapshot(text("snapshot"));"#,
            r#"console.log(JSON.stringify(root.textContent) + " " + root.hasAttribute("data-perry-prerendered"));"#,
        ),
        "\"live\" false"
    );
}

// The reader used the snapshot before the WASM booted. The live controls hold what was
// entered, and each callback hears of it once, the focused control's last, after the entry
// point has returned.
#[test]
fn the_swap_keeps_typed_text_caret_focus_checks_and_scroll() {
    assert_eq!(
        run_prerendered(
            FORM,
            r#"
snapshot(text("Name"), field("name"), toggle("agree"));
const [typed, box] = controls();
typed.value = "$& </div> 中文"; typed.setSelectionRange(2, 5, "backward"); document.activeElement = typed;
box.checked = true; root.childNodes[0].scrollTop = 30;
"#,
            r#"
const [live, liveBox] = controls();
console.log(live !== typed, liveBox !== box, JSON.stringify(live.value), live.selectionStart, live.selectionEnd, live.selectionDirection, document.activeElement === live, liveBox.checked, root.childNodes[0].scrollTop);
live.value = "more"; live.dispatchEvent({ type: "input" });
liveBox.checked = false; liveBox.dispatchEvent({ type: "change" });
"#,
        ),
        "agree true\ntyped $& </div> 中文 declared after App\n\
         true true \"$& </div> 中文\" 2 5 backward true true 30\n\
         typed more declared after App\nagree false"
    );
}

// A control the reader left alone keeps the value the program gave it, with no event: a
// range without a value attribute rests at its midpoint, which is not an entry.
#[test]
fn an_untouched_control_keeps_the_programs_value() {
    assert_eq!(
        run_prerendered(
            r#"
import { App, Slider, TextField, VStack, textfieldSetString } from "perry/ui";
const name = TextField("name", (s: string) => { console.log("typed", s); });
textfieldSetString(name, "from the program");
App({ title: "t", width: 320, height: 240, body: VStack(4, [
  name, Slider(0, 100, (v: number) => { console.log("slid", v); }),
]) });
"#,
            r#"snapshot(field("name"), h("input", { type: "range", min: "0", max: "100" }));"#,
            r#"console.log(controls().map(c => c.value).join("|"), document.activeElement === document.body);"#,
        ),
        "from the program|0 true"
    );
}

#[test]
fn the_swap_keeps_the_readers_text_selection() {
    assert_eq!(
        run_prerendered(
            r#"
import { App, Text, VStack } from "perry/ui";
App({ title: "t", width: 320, height: 240, body: VStack(4, [Text("first"), Text("second")]) });
"#,
            r#"
snapshot(text("first"), text("second"));
const spans = root.querySelectorAll("span");
selection.setBaseAndExtent(spans[0].childNodes[0], 1, spans[1].childNodes[0], 3);
"#,
            r#"
const now = root.querySelectorAll("span");
console.log(now[0] !== spans[0], selection.anchorNode === now[0].childNodes[0], selection.anchorOffset, selection.focusNode === now[1].childNodes[0], selection.focusOffset);
"#,
        ),
        "true true 1 true 3"
    );
}

// Where the live tree differs from the snapshot nothing is carried over, so a value never
// lands in another field. Each case changes one thing about `FORM`'s snapshot.
#[test]
fn a_mismatched_snapshot_keeps_nothing() {
    for before_boot in [
        r#"snapshot(text("Phone"), field("name"), toggle("agree"));"#,
        r#"snapshot(text("Name"), field("phone"), toggle("agree"));"#,
        r#"snapshot(field("name"), toggle("agree"));"#,
        r#"snapshot(text("Name"), h("textarea", { placeholder: "name" }), toggle("agree"));"#,
    ] {
        assert_eq!(
            run_prerendered(
                FORM,
                &format!(
                    r#"{before_boot}
controls()[0].value = "typed"; document.activeElement = controls()[0]; controls()[1].checked = true;"#
                ),
                r#"console.log(JSON.stringify(controls()[0].value), controls()[1].checked, document.activeElement === document.body, root.childNodes.length);"#,
            ),
            "\"\" false true 1",
            "{before_boot}"
        );
    }
}

// A nested list that differs is given up alone; its sibling list keeps what was entered.
#[test]
fn a_mismatch_is_confined_to_the_list_it_is_in() {
    assert_eq!(
        run_prerendered(
            r#"
import { App, HStack, Text, TextField, VStack } from "perry/ui";
App({ title: "t", width: 320, height: 240, body: VStack(4, [
  HStack(4, [Text("A"), TextField("a", (s: string) => {})]),
  HStack(4, [Text("B"), TextField("b", (s: string) => {})]),
]) });
"#,
            r#"
snapshot(h("div", {}, text("other"), field("a")), h("div", {}, text("B"), field("b")));
controls()[0].value = "lost"; controls()[1].value = "kept";
"#,
            r#"console.log(JSON.stringify(controls().map(c => c.value)));"#,
        ),
        r#"["","kept"]"#
    );
}

#[test]
fn the_swap_keeps_a_picked_option() {
    assert_eq!(
        run_prerendered(
            r#"
import { App, Picker, VStack, pickerAddItem } from "perry/ui";
const pick = Picker((i: number) => { console.log("picked", i); });
pickerAddItem(pick, "x"); pickerAddItem(pick, "y");
App({ title: "t", width: 320, height: 240, body: VStack(4, [pick]) });
"#,
            r#"
snapshot(h("select", {}, h("option", {}, "x"), h("option", {}, "y")));
controls()[0].selectedIndex = 1;
"#,
            r#"console.log(controls()[0].selectedIndex);"#,
        ),
        "picked 1\n1"
    );
}

// Equal text cut into options at another place is another list: index 1 of the snapshot's
// is not index 1 of the live one's.
#[test]
fn a_pick_is_dropped_when_the_options_differ_with_the_same_text() {
    assert_eq!(
        run_prerendered(
            r#"
import { App, Picker, VStack, pickerAddItem } from "perry/ui";
const pick = Picker((i: number) => { console.log("picked", i); });
pickerAddItem(pick, "A"); pickerAddItem(pick, "BC");
App({ title: "t", width: 320, height: 240, body: VStack(4, [pick]) });
"#,
            r#"
snapshot(h("select", {}, h("option", {}, "AB"), h("option", {}, "C")));
controls()[0].selectedIndex = 1;
"#,
            r#"console.log(controls()[0].selectedIndex);"#,
        ),
        "0"
    );
}

const SHARED_STATE: &str = r#"
import { App, State, TextField, VStack, stateBindTextfield, stateOnChange } from "perry/ui";
const s = State("");
const a = TextField("a", (t: string) => { console.log("a", t); });
const b = TextField("b", (t: string) => { console.log("b", t); });
stateBindTextfield(s, a); stateBindTextfield(s, b);
stateOnChange(s as any, (v: any) => { console.log("state", v); });
App({ title: "t", width: 320, height: 240, body: VStack(4, [a, b, TextField("c", (t: string) => { console.log("c", t); })]) });
"#;
const SHARED_STATE_SNAPSHOT: &str = r#"
console.warn = () => console.log("warned");
snapshot(field("a"), field("b"), field("c"));
const [one, two, three] = controls();
"#;

// One state holds one value. The fields are replayed in document order, each with its own
// entry, so the later one stands and no callback hears another field's text as its own.
#[test]
fn the_last_of_two_entries_for_one_state_stands_and_the_page_warns() {
    assert_eq!(
        run_prerendered(
            SHARED_STATE,
            &format!(
                r#"{SHARED_STATE_SNAPSHOT} one.value = "one"; two.value = "two"; three.value = "three";"#
            ),
            r#"console.log(controls().map(c => c.value).join("|"));"#,
        ),
        "a one\nstate one\nb two\nstate two\nc three\nwarned\ntwo|two|three"
    );
}

// The focused field is the one the reader was last in, so its entry stands, caret included.
#[test]
fn the_focused_entry_for_a_shared_state_stands() {
    assert_eq!(
        run_prerendered(
            SHARED_STATE,
            &format!(
                r#"{SHARED_STATE_SNAPSHOT} one.value = "one"; two.value = "two"; one.setSelectionRange(1, 2, "forward"); document.activeElement = one;"#
            ),
            r#"
const [live] = controls();
console.log(controls().map(c => c.value).join("|"), live.selectionStart, live.selectionEnd, document.activeElement === live);
"#,
        ),
        "b two\nstate two\na one\nstate one\nwarned\none|one| 1 2 true"
    );
}

#[test]
fn one_entry_for_a_shared_state_reaches_the_other_field_without_a_warning() {
    assert_eq!(
        run_prerendered(
            SHARED_STATE,
            &format!(r#"{SHARED_STATE_SNAPSHOT} two.value = "two";"#),
            r#"console.log(controls().map(c => c.value).join("|"));"#,
        ),
        "b two\nstate two\ntwo|two|"
    );
}

// The first pick's callback changes the second list: the reader's index there points at
// nothing they chose.
#[test]
fn a_pick_is_dropped_when_an_earlier_entry_changed_its_options() {
    assert_eq!(
        run_prerendered(
            r#"
import { App, Picker, VStack, pickerAddItem } from "perry/ui";
const city = Picker((i: number) => { console.log("city", i); });
const country = Picker((i: number) => { console.log("country", i); pickerAddItem(city, "z"); });
for (const p of [country, city]) { pickerAddItem(p, "x"); pickerAddItem(p, "y"); }
App({ title: "t", width: 320, height: 240, body: VStack(4, [country, city]) });
"#,
            r#"
console.warn = () => console.log("warned");
const list = () => h("select", {}, h("option", {}, "x"), h("option", {}, "y"));
snapshot(list(), list());
for (const c of controls()) c.selectedIndex = 1;
"#,
            "",
        ),
        "country 1\nwarned"
    );
}

// The stack's text is equal but its children are not, so an offset counting them does not
// carry over, and dropping the selection leaves the rest of the restore to finish.
#[test]
fn a_selection_whose_offsets_no_longer_fit_is_dropped_alone() {
    assert_eq!(
        run_prerendered(
            r#"
import { App, HStack, Text, TextField, VStack } from "perry/ui";
App({ title: "t", width: 320, height: 240, body: VStack(4, [
  HStack(4, [Text("ABC")]), TextField("name", (s: string) => { console.log("typed", s); }),
]) });
"#,
            r#"
snapshot(h("div", {}, text("A"), text("B"), text("C")), field("name"));
controls()[0].value = "kept"; root.childNodes[0].scrollTop = 30;
const row = root.childNodes[0].childNodes[0];
selection.setBaseAndExtent(row, 0, row, 3);
"#,
            r#"console.log(controls()[0].value, root.childNodes[0].scrollTop, selection.anchorNode);"#,
        ),
        "typed kept\nkept 30 null"
    );
}

// Where the children are the same ones, an offset that counts them carries over.
#[test]
fn a_selection_of_whole_elements_is_kept() {
    assert_eq!(
        run_prerendered(
            r#"
import { App, HStack, Text, VStack } from "perry/ui";
App({ title: "t", width: 320, height: 240, body: VStack(4, [HStack(4, [Text("A"), Text("B")])]) });
"#,
            r#"
snapshot(h("div", {}, text("A"), text("B")));
const row = root.childNodes[0].childNodes[0];
selection.setBaseAndExtent(row, 0, row, 2);
"#,
            r#"console.log(selection.anchorNode === root.childNodes[0].childNodes[0], selection.anchorNode !== row, selection.focusOffset);"#,
        ),
        "true true 2"
    );
}

// `first` rebuilds the rows below it through a state, `rows` deciding what its render makes.
fn rebuilt_rows(rows: &str) -> String {
    format!(
        r#"
import {{ App, ForEach, State, TextField, VStack }} from "perry/ui";
const n = State(2);
const order: string[] = ["x", "y"];
{rows}
const list = ForEach(n, (i: number) => row(i));
const first = TextField("first", (t: string) => {{ console.log("first", t); order.reverse(); n.set(2); }});
App({{ title: "t", width: 320, height: 240, body: VStack(4, [first, list]) }});
"#
    )
}
const ROWS_SNAPSHOT: &str = r#"
console.warn = () => console.log("warned");
snapshot(field("first"), h("div", {}, field("row"), field("row")));
"#;
const FRESH_ROWS: &str = r#"
function row(i: number) { const key = order[i]; return TextField("row", (t: string) => { console.log("row", key, t); }); }
"#;

// The first entry's callback rebuilt the rows, so the second one's control is gone. The new
// control in its place belongs to another record: nothing is put there, no listener of a
// removed control runs, and the page warns.
#[test]
fn an_entry_whose_control_an_earlier_callback_removed_is_dropped_with_a_warning() {
    assert_eq!(
        run_prerendered(
            &rebuilt_rows(FRESH_ROWS),
            &format!(
                r#"{ROWS_SNAPSHOT} controls()[0].value = "one"; controls()[1].value = "for x";"#
            ),
            r#"console.log(controls().map(c => c.value).join("|"), controls().length);"#,
        ),
        "first one\nwarned\none|| 3"
    );
}

// A row that rebuilds the list it is in has had its entry heard; the rows after it have not.
#[test]
fn a_row_that_rebuilds_its_own_list_is_heard_once() {
    assert_eq!(
        run_prerendered(
            &rebuilt_rows(
                r#"
function row(i: number) { const key = order[i]; return TextField("row", (t: string) => { console.log("row", key, t); n.set(2); }); }
"#
            ),
            &format!(
                r#"{ROWS_SNAPSHOT} controls()[1].value = "for x"; controls()[2].value = "for y";"#
            ),
            r#"console.log(controls().map(c => c.value).join("|"));"#,
        ),
        "row x for x\nwarned\n||"
    );
}

#[test]
fn an_entry_heard_before_its_control_is_removed_does_not_warn() {
    assert_eq!(
        run_prerendered(
            &rebuilt_rows(FRESH_ROWS),
            &format!(
                r#"{ROWS_SNAPSHOT} controls()[0].value = "one"; controls()[1].value = "for x"; document.activeElement = controls()[0];"#
            ),
            r#"console.log(controls().map(c => c.value).join("|"));"#,
        ),
        "row x for x\nfirst one\none||"
    );
}

// Rows that keep their widgets stay in the page through the rebuild, moved or not: the entry
// follows its control.
#[test]
fn an_entry_follows_a_control_that_a_rebuild_moved() {
    assert_eq!(
        run_prerendered(
            &rebuilt_rows(
                r#"
const kept: any = { x: TextField("row", (t: string) => { console.log("row x", t); }), y: TextField("row", (t: string) => { console.log("row y", t); }) };
function row(i: number) { return kept[order[i]]; }
"#
            ),
            &format!(
                r#"{ROWS_SNAPSHOT} controls()[0].value = "one"; controls()[1].value = "for x";"#
            ),
            r#"console.log(controls().map(c => c.value).join("|"));"#,
        ),
        "first one\nrow x for x\none||for x"
    );
}

// `FORM` as `--prerender` writes it: each element numbered in the order the program creates
// it, the children of a stack before the stack.
const FORM_ADOPTABLE: &str = r#"
const page = root.appendChild(at(6, h("div", {},
  at(1, text("Name")), at(2, field("name")),
  at(3, h("label", {}, at(4, h("input", { type: "checkbox" })), at(5, text("agree")))))));
"#;
const READER_ENTRIES: &str = r#"
const [typed, box] = controls();
typed.value = "kept"; typed.setSelectionRange(1, 3, "forward"); document.activeElement = typed;
box.checked = true; page.scrollTop = 30; detached = 0;
"#;

// The live UI is the prerendered page itself: no node is replaced or even moved, so what the
// reader did stays where it is, and the program hears of each entry once, as with the swap.
#[test]
fn adoption_keeps_the_prerendered_nodes_and_the_readers_entries() {
    assert_eq!(
        run_prerendered(
            FORM,
            &format!("{FORM_ADOPTABLE}{READER_ENTRIES}"),
            r#"
const [live, liveBox] = controls();
console.log(live === typed, liveBox === box, root.childNodes[0] === page, detached, JSON.stringify(live.value), live.selectionStart, live.selectionEnd, live.selectionDirection, document.activeElement === live, liveBox.checked, page.scrollTop, root.hasAttribute("data-perry-prerendered"));
live.value = "more"; live.dispatchEvent({ type: "input" });
liveBox.checked = false; liveBox.dispatchEvent({ type: "change" });
"#,
        ),
        "agree true\ntyped kept declared after App\n\
         true true true 0 \"kept\" 1 3 forward true true 30 false\n\
         typed more declared after App\nagree false"
    );
}

// The reader did nothing: the adopted page shows what the program set, and nothing fires.
#[test]
fn an_untouched_adopted_page_fires_nothing() {
    assert_eq!(
        run_prerendered(
            r#"
import { App, Slider, TextField, VStack, textfieldSetString } from "perry/ui";
const name = TextField("name", (s: string) => { console.log("typed", s); });
textfieldSetString(name, "from the program");
App({ title: "t", width: 320, height: 240, body: VStack(4, [
  name, Slider(0, 100, (v: number) => { console.log("slid", v); }),
]) });
"#,
            r#"
const page = root.appendChild(at(3, h("div", {},
  at(1, h("input", { type: "text", placeholder: "name", value: "from the program" })),
  at(2, h("input", { type: "range", min: "0", max: "100", value: "0", step: "any" })))));
const before = controls();
"#,
            r#"console.log(controls().map(c => c.value).join("|"), controls().every((c, i) => c === before[i]), detached);"#,
        ),
        "from the program|0 true 0"
    );
}

#[test]
fn adoption_keeps_a_picked_option_and_the_text_selection() {
    assert_eq!(
        run_prerendered(
            r#"
import { App, Picker, Text, VStack, pickerAddItem } from "perry/ui";
const pick = Picker((i: number) => { console.log("picked", i); });
pickerAddItem(pick, "x"); pickerAddItem(pick, "y");
App({ title: "t", width: 320, height: 240, body: VStack(4, [Text("first"), pick]) });
"#,
            r#"
root.appendChild(at(5, h("div", {}, at(4, text("first")),
  at(1, h("select", {}, at(2, h("option", {}, "x")), at(3, h("option", {}, "y")))))));
const [picked] = controls(); picked.selectedIndex = 1;
const words = root.querySelector("span").childNodes[0];
selection.setBaseAndExtent(words, 1, words, 4); detached = 0;
"#,
            r#"console.log(controls()[0] === picked, picked.selectedIndex, selection.anchorNode === words, selection.anchorOffset, selection.focusOffset, detached);"#,
        ),
        "picked 1\ntrue 1 true 1 4 0"
    );
}

// Numbered as if the prerender had created one element more first: the second creation
// finds a `span` where it makes an `input`. Nothing is adopted, the page is swapped, and the
// reader's entries move to the new controls as the swap moves them.
#[test]
fn a_mismatch_from_the_start_falls_back_to_the_swap_with_the_entries() {
    assert_eq!(
        run_prerendered(
            FORM,
            &format!(
                r#"
const page = root.appendChild(at(7, h("div", {{}},
  at(2, text("Name")), at(3, field("name")),
  at(4, h("label", {{}}, at(5, h("input", {{ type: "checkbox" }})), at(6, text("agree")))))));
{READER_ENTRIES}"#
            ),
            r#"
const [live, liveBox] = controls();
console.log(live !== typed, liveBox !== box, JSON.stringify(live.value), live.selectionStart, live.selectionEnd, live.selectionDirection, document.activeElement === live, liveBox.checked, root.childNodes[0].scrollTop, root.childNodes.length);
"#,
        ),
        "agree true\ntyped kept declared after App\n\
         true true \"kept\" 1 3 forward true true 30 1"
    );
}

// The fifth creation finds a `b` where the program makes a `span`, so the first four are
// adopted and the rest are new. The prerendered nodes left over go; an adopted control is the
// reader's own wherever the new stack put it, even in a list that no longer pairs by position.
#[test]
fn a_mismatch_partway_keeps_the_adopted_controls_and_drops_the_rest() {
    assert_eq!(
        run_prerendered(
            FORM,
            &format!(
                r#"
const page = root.appendChild(at(6, h("div", {{}},
  at(1, text("Name")), at(2, field("name")),
  at(3, h("label", {{}}, at(4, h("input", {{ type: "checkbox" }})), at(5, h("b", {{}}, "agree")))))));
{READER_ENTRIES}"#
            ),
            r#"
const [live, liveBox] = controls();
console.log(live === typed, liveBox === box, root.querySelector("b") === null, root.childNodes[0] !== page, root.childNodes.length, JSON.stringify(live.value), live.selectionStart, live.selectionEnd, document.activeElement === live, liveBox.checked);
"#,
        ),
        "agree true\ntyped kept declared after App\n\
         true true true true 1 \"kept\" 1 3 true true"
    );
}

// What `--prerender` relies on: with `__perryPrerender` set, each element is numbered in
// creation order. Without it, and without a prerendered root, nothing is numbered.
#[test]
fn the_prerender_run_numbers_elements_in_creation_order() {
    for (before_boot, expected) in [
        (
            "globalThis.__perryPrerender = true; root.removeAttribute(\"data-perry-prerendered\");",
            "DIV6 SPAN1 INPUT2 LABEL3 INPUT4 SPAN5",
        ),
        (
            "root.removeAttribute(\"data-perry-prerendered\");",
            "DIV SPAN INPUT LABEL INPUT SPAN",
        ),
    ] {
        assert_eq!(
            run_prerendered(
                FORM,
                before_boot,
                r#"console.log(root.querySelectorAll("*").map(e => e.nodeName + (e.getAttribute("data-perry-id") ?? "")).join(" "));"#,
            ),
            expected,
            "{before_boot}"
        );
    }
}

/// Builds the driver's markup into `PAGE_DOM` nodes: tags, quoted attributes, text and the
/// five entities the driver writes.
const PARSE_MARKUP: &str = r#"
const parseMarkup = html => {
  const top = new El("div"), stack = [top];
  const decode = s => s.replace(/&(amp|lt|gt|quot|nbsp);/g, (_, e) => ({ amp: "&", lt: "<", gt: ">", quot: '"', nbsp: "\u00a0" })[e]);
  for (const m of html.matchAll(/<(\/?)([a-z0-9]+)((?:\s+[\w-]+(?:="[^"]*")?)*)>|([^<]+)/g)) {
    const parent = stack[stack.length - 1];
    if (m[4] !== undefined) { parent.appendChild(new Text(decode(m[4]))); continue; }
    if (m[1]) { stack.pop(); continue; }
    const el = new El(m[2]);
    for (const a of m[3].matchAll(/([\w-]+)(?:="([^"]*)")?/g)) el.setAttribute(a[1], decode(a[2] ?? ""));
    parent.appendChild(el);
    if (!["input", "hr", "img", "br"].includes(m[2])) stack.push(el);
  }
  return [...top.childNodes];
};
"#;

fn js_string(s: &str) -> String {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    format!("\"{escaped}\"")
}

// End to end: the driver renders `FORM` in Node, the reader types into that markup, and the
// page that boots on it keeps the very nodes, with what was typed.
#[test]
fn a_page_rendered_by_the_driver_is_adopted_with_what_the_reader_typed() {
    let Ok(node) = crate::prerender::find_node() else {
        eprintln!("skipped: the driver needs `node` on PATH, and there is none");
        return;
    };
    let page = crate::WebPage::compile(&lower_web_modules(&[("splice", FORM)]), false);
    let markup = crate::prerender::render(
        &node,
        &page.script,
        &page.wasm_b64,
        crate::prerender::TIMEOUT,
    )
    .unwrap();
    assert_eq!(markup.matches("data-perry-id=").count(), 6, "{markup}");
    assert_eq!(
        run_prerendered(
            FORM,
            &format!(
                r#"{PARSE_MARKUP}
for (const n of parseMarkup({})) root.appendChild(n);
const page = root.childNodes[0];
{READER_ENTRIES}"#,
                js_string(&markup)
            ),
            r#"
const [live, liveBox] = controls();
console.log(live === typed, liveBox === box, root.childNodes[0] === page, detached, JSON.stringify(live.value), live.selectionStart, live.selectionEnd, document.activeElement === live, liveBox.checked, page.scrollTop);
"#,
        ),
        "agree true\ntyped kept declared after App\n\
         true true true 0 \"kept\" 1 3 true true 30"
    );
}
