"use strict";
// `perry compile --target web --prerender`: runs a page's script once in Node, against the
// part of the DOM that the runtime's widget layer uses, and writes what the program rendered
// into `#perry-root` as HTML. Usage: node prerender_driver.cjs <dir>, where <dir> holds
// `page.js` (the page's runtime script) and `wasm.b64`; the result goes to `<dir>/root.html`.
// The page runs with `__perryPrerender` set, so the runtime numbers each element it creates
// (`data-perry-id`) and the browser can adopt the same nodes at boot.
//
// Settled: `bootPerryWasm` has resolved (the entry point returned), then the event loop has
// run a whole turn, timers due at 0 ms included, with no change to the DOM. Work that waits
// on a later timer, a frame or the network is not waited for: `fetch` never settles and
// `requestAnimationFrame` never fires here, so the build is the same on every machine.
const fs = require("fs");
const path = require("path");
const vm = require("vm");

const SETTLE_MS = 10000;
const dir = process.argv[2];
let mutations = 0;

const escapes = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", " ": "&nbsp;" };
const escText = s => String(s).replace(/[&<> ]/g, c => escapes[c]);
const escAttr = s => String(s).replace(/[&" ]/g, c => escapes[c]);
const VOID = new Set(["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"]);
const RAW = new Set(["script", "style"]);

class Node {
  constructor() { this.childNodes = []; this.parentNode = null; }
  get firstChild() { return this.childNodes[0] || null; }
  get lastChild() { return this.childNodes[this.childNodes.length - 1] || null; }
  get nextSibling() { const p = this.parentNode; return p ? p.childNodes[p.childNodes.indexOf(this) + 1] || null : null; }
  get previousSibling() { const p = this.parentNode; return p ? p.childNodes[p.childNodes.indexOf(this) - 1] || null : null; }
  get parentElement() { return this.parentNode instanceof Element ? this.parentNode : null; }
  get isConnected() { let n = this; while (n.parentNode) n = n.parentNode; return n === document.documentElement; }
  hasChildNodes() { return this.childNodes.length > 0; }
  appendChild(c) { return this.insertBefore(c, null); }
  insertBefore(c, ref) {
    if (c instanceof Fragment) { for (const k of c.childNodes.slice()) this.insertBefore(k, ref); return c; }
    if (c.parentNode) c.parentNode.removeChild(c);
    const i = ref ? this.childNodes.indexOf(ref) : -1;
    if (i < 0) this.childNodes.push(c); else this.childNodes.splice(i, 0, c);
    c.parentNode = this; mutations++;
    return c;
  }
  removeChild(c) {
    const i = this.childNodes.indexOf(c);
    if (i >= 0) { this.childNodes.splice(i, 1); c.parentNode = null; mutations++; }
    return c;
  }
  replaceChild(n, old) { this.insertBefore(n, old); return this.removeChild(old); }
  append(...ns) { for (const n of ns) this.appendChild(typeof n === "string" ? new Text(n) : n); }
  prepend(...ns) { const first = this.firstChild; for (const n of ns) this.insertBefore(typeof n === "string" ? new Text(n) : n, first); }
  replaceChildren(...ns) { for (const c of this.childNodes.slice()) this.removeChild(c); this.append(...ns); }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
  contains(n) { for (; n; n = n.parentNode) if (n === this) return true; return false; }
  get textContent() { return this.childNodes.map(c => (c.nodeType === 8 ? "" : c.textContent)).join(""); }
  set textContent(v) {
    for (const c of this.childNodes) c.parentNode = null;
    this.childNodes = []; mutations++;
    if (v !== null && v !== undefined && v !== "") this.appendChild(new Text(v));
  }
  addEventListener() {}
  removeEventListener() {}
  dispatchEvent() { return true; }
}
class Text extends Node {
  constructor(data) { super(); this.nodeType = 3; this.nodeName = "#text"; this._data = String(data); }
  get data() { return this._data; }
  set data(v) { this._data = String(v); mutations++; }
  get nodeValue() { return this._data; }
  get textContent() { return this._data; }
  set textContent(v) { this.data = v; }
  cloneNode() { return new Text(this._data); }
}
class Comment extends Node {
  constructor(data) { super(); this.nodeType = 8; this.nodeName = "#comment"; this.data = String(data); }
  cloneNode() { return new Comment(this.data); }
}
class Fragment extends Node {
  constructor() { super(); this.nodeType = 11; this.nodeName = "#document-fragment"; }
}
// Markup assigned through `innerHTML` is kept as written: the page parses it in the browser.
class Markup extends Node {
  constructor(html) { super(); this.nodeType = -1; this.html = String(html); }
  get textContent() { return this.html.replace(/<[^>]*>/g, ""); }
  cloneNode() { return new Markup(this.html); }
}

function makeStyle() {
  const props = new Map();
  const kebab = k => (k.startsWith("--") ? k : k.replace(/[A-Z]/g, m => "-" + m.toLowerCase()).replace(/^(webkit|moz|ms)-/, "-$1-"));
  const api = {
    setProperty(k, v) { if (v === null || v === undefined || v === "") props.delete(k); else props.set(k, String(v)); mutations++; },
    removeProperty(k) { const v = props.get(k) || ""; props.delete(k); mutations++; return v; },
    getPropertyValue(k) { return props.get(k) || ""; },
    get cssText() { return Array.from(props, ([k, v]) => `${k}: ${v};`).join(" "); },
    set cssText(t) {
      props.clear(); mutations++;
      for (const d of String(t).split(";")) { const i = d.indexOf(":"); if (i > 0) props.set(d.slice(0, i).trim(), d.slice(i + 1).trim()); }
    },
    get length() { return props.size; },
  };
  return new Proxy(api, {
    get(t, k) { return typeof k !== "string" || k in t ? Reflect.get(t, k) : props.get(kebab(k)) || ""; },
    set(t, k, v) { if (k === "cssText") t.cssText = v; else t.setProperty(kebab(k), v); return true; },
  });
}

// Properties a page sets that the browser reflects in an attribute.
const STRING_ATTRS = { id: "id", className: "class", htmlFor: "for", type: "type", name: "name", placeholder: "placeholder",
  min: "min", max: "max", step: "step", src: "src", alt: "alt", href: "href", title: "title", accept: "accept",
  target: "target", rel: "rel", rows: "rows", cols: "cols", size: "size", preload: "preload", lang: "lang",
  dir: "dir", role: "role", ariaLabel: "aria-label", ariaHidden: "aria-hidden", tabIndex: "tabindex",
  width: "width", height: "height", draggable: "draggable", autocomplete: "autocomplete", inputMode: "inputmode", pattern: "pattern" };
const BOOL_ATTRS = { disabled: "disabled", hidden: "hidden", readOnly: "readonly", required: "required", multiple: "multiple",
  autofocus: "autofocus", open: "open", controls: "controls", autoplay: "autoplay", loop: "loop", muted: "muted" };

class Element extends Node {
  constructor(tag) {
    super();
    this.nodeType = 1; this.localName = String(tag).toLowerCase(); this.tagName = this.nodeName = this.localName.toUpperCase();
    this.attrs = new Map(); this.style = makeStyle(); this.scrollTop = 0; this.scrollLeft = 0;
  }
  getAttribute(k) { return k === "style" ? (this.style.length ? this.style.cssText : this.attrs.has(k) ? "" : null) : this.attrs.has(k) ? this.attrs.get(k) : null; }
  setAttribute(k, v) { k = String(k).toLowerCase(); if (k === "style") this.style.cssText = v; else { this.attrs.set(k, String(v)); mutations++; } }
  removeAttribute(k) { if (k === "style") this.style.cssText = ""; this.attrs.delete(k); mutations++; }
  hasAttribute(k) { return this.attrs.has(k) || (k === "style" && this.style.length > 0); }
  toggleAttribute(k, force) { const on = force === undefined ? !this.hasAttribute(k) : force; if (on) this.setAttribute(k, ""); else this.removeAttribute(k); return on; }
  get attributes() { return Array.from(this.attrs, ([name, value]) => ({ name, value })); }
  get children() { return this.childNodes.filter(c => c.nodeType === 1); }
  get childElementCount() { return this.children.length; }
  get firstElementChild() { return this.children[0] || null; }
  get lastElementChild() { const c = this.children; return c[c.length - 1] || null; }
  get classList() {
    const get = () => (this.attrs.get("class") || "").split(/\s+/).filter(Boolean);
    const put = l => this.setAttribute("class", l.join(" "));
    return {
      add: (...c) => put([...new Set([...get(), ...c])]),
      remove: (...c) => put(get().filter(x => !c.includes(x))),
      toggle: (c, force) => { const on = force === undefined ? !get().includes(c) : force; on ? put([...new Set([...get(), c])]) : put(get().filter(x => x !== c)); return on; },
      contains: c => get().includes(c),
    };
  }
  get innerHTML() { return this.childNodes.map(serialize).join(""); }
  set innerHTML(v) { this.textContent = ""; if (v !== null && v !== undefined && v !== "") this.appendChild(new Markup(v)); }
  get innerText() { return this.textContent; }
  set innerText(v) { this.textContent = v; }
  get value() {
    if (this.localName === "select") { const o = this.options[this.selectedIndex]; return o ? o.value : ""; }
    if (this.localName === "option") return this.attrs.has("value") ? this.attrs.get("value") : this.textContent;
    if (this.localName === "textarea") return this._value !== undefined ? this._value : this.textContent;
    return this._value !== undefined ? this._value : this.attrs.get("value") || (this.type === "checkbox" || this.type === "radio" ? "on" : "");
  }
  set value(v) {
    v = v === null || v === undefined ? "" : String(v); mutations++;
    if (this.localName === "select") this.selectedIndex = this.options.findIndex(o => o.value === v);
    else if (this.localName === "progress" || this.localName === "option" || this.localName === "meter") this.attrs.set("value", v);
    else this._value = v;
  }
  get checked() { return this._checked !== undefined ? this._checked : this.attrs.has("checked"); }
  set checked(v) { this._checked = !!v; mutations++; }
  get options() { return this.querySelectorAll("option"); }
  get selectedIndex() {
    if (this._selectedIndex !== undefined) return this._selectedIndex;
    const i = this.options.findIndex(o => o.attrs.has("selected"));
    return i >= 0 || Number(this.attrs.get("size")) > 1 || this.attrs.has("multiple") ? i : this.options.length ? 0 : -1;
  }
  set selectedIndex(i) { this._selectedIndex = Number(i); mutations++; }
  get selected() { const s = this.closest("select"); return s ? s.options[s.selectedIndex] === this : this.attrs.has("selected"); }
  set selected(v) { const s = this.closest("select"); if (s && v) s.selectedIndex = s.options.indexOf(this); }
  closest(sel) { for (let n = this; n instanceof Element; n = n.parentNode) if (n.matches(sel)) return n; return null; }
  matches(sel) { return String(sel).split(",").some(s => matchesChain(this, s.trim().split(/\s+/))); }
  querySelectorAll(sel) { const out = []; const walk = n => { for (const c of n.children) { if (c.matches(sel)) out.push(c); walk(c); } }; walk(this); return out; }
  querySelector(sel) { return this.querySelectorAll(sel)[0] || null; }
  getElementsByTagName(t) { return this.querySelectorAll(t); }
  cloneNode(deep) {
    const c = new Element(this.localName);
    for (const [k, v] of this.attrs) c.attrs.set(k, v);
    c.style.cssText = this.style.cssText;
    if (deep) for (const k of this.childNodes) c.appendChild(k.cloneNode(true));
    return c;
  }
  getBoundingClientRect() { return { x: 0, y: 0, top: 0, left: 0, right: 0, bottom: 0, width: 0, height: 0 }; }
  getClientRects() { return []; }
  getContext() { return canvasContext; }
  focus() { document.activeElement = this; }
  blur() { if (document.activeElement === this) document.activeElement = document.body; }
  click() {} select() {} setSelectionRange() {} scrollIntoView() {} scrollTo() {} scrollBy() {}
  animate() { return { finished: Promise.resolve(), cancel() {}, play() {}, pause() {} }; }
  play() { return Promise.resolve(); } pause() {} load() {}
  attachShadow() { throw new Error("perry --prerender: shadow roots are not supported"); }
}
for (const [prop, attr] of Object.entries(STRING_ATTRS)) {
  Object.defineProperty(Element.prototype, prop, {
    get() { return this.attrs.get(attr) || ""; },
    set(v) { this.setAttribute(attr, v); },
  });
}
for (const [prop, attr] of Object.entries(BOOL_ATTRS)) {
  Object.defineProperty(Element.prototype, prop, {
    get() { return this.attrs.has(attr); },
    set(v) { if (v) this.setAttribute(attr, ""); else this.removeAttribute(attr); },
  });
}
Object.defineProperty(Element.prototype, "dataset", {
  get() {
    const el = this, key = k => "data-" + k.replace(/[A-Z]/g, m => "-" + m.toLowerCase());
    return new Proxy({}, { get: (_, k) => el.getAttribute(key(String(k))) ?? undefined, set: (_, k, v) => { el.setAttribute(key(String(k)), v); return true; } });
  },
});

// `tag#id.class[attr="v"]`, compound selectors joined by descendant combinators.
function matchesOne(el, s) {
  const m = /^([a-zA-Z*][\w-]*)?((?:[#.][\w-]+|\[[^\]]+\])*)$/.exec(s);
  if (!m) throw new Error(`perry --prerender: unsupported selector "${s}"`);
  if (m[1] && m[1] !== "*" && m[1].toLowerCase() !== el.localName) return false;
  for (const part of m[2].match(/[#.][\w-]+|\[[^\]]+\]/g) || []) {
    if (part[0] === "#" && el.attrs.get("id") !== part.slice(1)) return false;
    if (part[0] === "." && !el.classList.contains(part.slice(1))) return false;
    if (part[0] === "[") {
      const [, k, v] = /^\[\s*([\w-]+)\s*(?:=\s*"?([^"\]]*)"?)?\s*\]$/.exec(part) || [];
      if (!k || !el.hasAttribute(k) || (v !== undefined && el.getAttribute(k) !== v)) return false;
    }
  }
  return true;
}
function matchesChain(el, parts) {
  if (!matchesOne(el, parts[parts.length - 1])) return false;
  const rest = parts.slice(0, -1);
  if (!rest.length) return true;
  for (let a = el.parentNode; a instanceof Element; a = a.parentNode) if (matchesChain(a, rest)) return true;
  return false;
}

function attrsOf(el) {
  const out = new Map(el.attrs);
  out.delete("style");
  if (el.style.length) out.set("style", el.style.cssText);
  if (el.localName === "input") {
    if (el._value !== undefined) out.set("value", el._value);
    if (el._checked !== undefined) { if (el._checked) out.set("checked", ""); else out.delete("checked"); }
  }
  if (el.localName === "option") {
    const s = el.closest("select");
    if (s && s._selectedIndex !== undefined) { if (el.selected) out.set("selected", ""); else out.delete("selected"); }
  }
  return out;
}
function serialize(n) {
  if (n.nodeType === 3) return n.parentNode && RAW.has(n.parentNode.localName) ? n.data : escText(n.data);
  if (n.nodeType === 8) return `<!--${n.data.replace(/--/g, "- -")}-->`;
  if (n.nodeType === -1) return n.html;
  if (n.nodeType !== 1) return n.childNodes.map(serialize).join("");
  let out = "<" + n.localName;
  for (const [k, v] of attrsOf(n)) out += v === "" ? ` ${k}` : ` ${k}="${escAttr(v)}"`;
  out += ">";
  if (VOID.has(n.localName)) return out;
  if (n.localName === "textarea") out += escText(n.value);
  else out += n.childNodes.map(serialize).join("");
  return out + `</${n.localName}>`;
}

const canvasContext = new Proxy({}, {
  get(_, k) {
    if (k === "measureText") return () => ({ width: 0 });
    if (k === "createLinearGradient" || k === "createRadialGradient" || k === "createPattern") return () => ({ addColorStop() {} });
    if (k === "getImageData" || k === "createImageData") return () => ({ data: new Uint8ClampedArray(4), width: 1, height: 1 });
    return () => {};
  },
  set() { return true; },
});

const html = new Element("html"), head = new Element("head"), body = new Element("body");
html.appendChild(head); html.appendChild(body);
const root = new Element("div"); root.setAttribute("id", "perry-root"); body.appendChild(root);
const selection = { anchorNode: null, focusNode: null, anchorOffset: 0, focusOffset: 0, isCollapsed: true, rangeCount: 0,
  removeAllRanges() {}, addRange() {}, setBaseAndExtent() {}, collapse() {}, toString: () => "" };
const document = {
  nodeType: 9, documentElement: html, head, body, title: "", hidden: false, visibilityState: "visible",
  readyState: "complete", baseURI: "http://localhost/", cookie: "", activeElement: body,
  createElement: tag => new Element(tag),
  createElementNS: (_, tag) => new Element(tag),
  createTextNode: t => new Text(t),
  createComment: t => new Comment(t),
  createDocumentFragment: () => new Fragment(),
  getElementById: id => html.querySelector(`#${id}`),
  querySelector: s => html.querySelector(s),
  querySelectorAll: s => html.querySelectorAll(s),
  getElementsByTagName: t => html.querySelectorAll(t),
  getSelection: () => selection,
  addEventListener() {}, removeEventListener() {}, dispatchEvent() { return true; },
};
class Storage {
  constructor() { this.m = new Map(); }
  get length() { return this.m.size; }
  key(i) { return Array.from(this.m.keys())[i] ?? null; }
  getItem(k) { return this.m.has(String(k)) ? this.m.get(String(k)) : null; }
  setItem(k, v) { this.m.set(String(k), String(v)); }
  removeItem(k) { this.m.delete(String(k)); }
  clear() { this.m.clear(); }
}
class Observer { observe() {} unobserve() {} disconnect() {} takeRecords() { return []; } }
const set = (k, value) => Object.defineProperty(globalThis, k, { value, writable: true, configurable: true });
const url = new URL("http://localhost/");
const globals = {
  window: globalThis, self: globalThis, parent: globalThis, top: globalThis, document,
  innerWidth: 1280, innerHeight: 800, outerWidth: 1280, outerHeight: 800, devicePixelRatio: 1,
  screen: { width: 1280, height: 800, availWidth: 1280, availHeight: 800, orientation: { type: "landscape-primary", angle: 0 } },
  location: { href: url.href, origin: url.origin, protocol: url.protocol, host: url.host, hostname: url.hostname, port: "",
    pathname: "/", search: "", hash: "", assign() {}, replace() {}, reload() {}, toString: () => url.href },
  history: { length: 1, state: null, pushState() {}, replaceState() {}, back() {}, forward() {}, go() {} },
  navigator: { userAgent: "perry-prerender", language: "en", languages: ["en"], onLine: true, hardwareConcurrency: 1,
    platform: "", clipboard: { writeText: async () => {}, readText: async () => "" }, mediaSession: { metadata: null, setActionHandler() {} } },
  localStorage: new Storage(), sessionStorage: new Storage(),
  matchMedia: media => ({ matches: false, media, onchange: null, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} }),
  getComputedStyle: el => el.style,
  getSelection: () => selection,
  requestAnimationFrame: () => 0, cancelAnimationFrame() {},
  requestIdleCallback: () => 0, cancelIdleCallback() {},
  addEventListener() {}, removeEventListener() {}, postMessage() {}, scrollTo() {}, scrollBy() {},
  alert() {}, confirm: () => false, prompt: () => null, open: () => null, close() {}, focus() {}, blur() {},
  fetch: () => new Promise(() => {}),
  ResizeObserver: Observer, IntersectionObserver: Observer, MutationObserver: Observer,
  Node, Text, Element, HTMLElement: Element, Image: class extends Element { constructor() { super("img"); } },
  KeyboardEvent: class extends Event {}, MouseEvent: class extends Event {}, InputEvent: class extends Event {},
  CSS: { supports: () => false, escape: s => String(s) },
  __perryPrerender: true,
};
for (const [k, v] of Object.entries(globals)) set(k, v);
// The page's own output is not the result, so it goes to stderr.
for (const k of ["log", "info", "debug"]) console[k] = console.error;

function fail(message) {
  process.stderr.write(`perry --prerender: ${message}\n`);
  process.exit(1);
}
process.on("uncaughtException", e => fail(`the page threw: ${e && e.stack ? e.stack : e}`));
process.on("unhandledRejection", e => fail(`the page threw: ${e && e.stack ? e.stack : e}`));

(async () => {
  const script = fs.readFileSync(path.join(dir, "page.js"), "utf8");
  const wasm = fs.readFileSync(path.join(dir, "wasm.b64"), "utf8").trim();
  set("__perryWasmB64", wasm);
  vm.runInThisContext(script, { filename: "page.js" });
  await globalThis.bootPerryWasm(wasm);
  const deadline = Date.now() + SETTLE_MS;
  const turn = () => new Promise(r => setTimeout(() => setImmediate(r), 0));
  for (let seen = -1; seen !== mutations;) {
    if (Date.now() > deadline) fail(`the page was still changing its DOM ${SETTLE_MS / 1000} s after boot`);
    seen = mutations;
    await turn();
  }
  fs.writeFileSync(path.join(dir, "root.html"), root.childNodes.map(serialize).join(""));
  process.exit(0);
})().catch(e => fail(`the page failed to boot: ${e && e.stack ? e.stack : e}`));
