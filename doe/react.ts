// react-reconcile: React 19.2.6 reconciliation of a 240-row keyed list with react-test-renderer 19.2.6 (MIT; the real
// reconciler with a no-op host), NODE_ENV=production. One memoised row per message (markdown-ish text -> elements:
// paragraphs, inline code, bold, lists, fenced code); mount, 100 streaming updates (edit last row, append every 4th),
// then 5 switches to another 240-row list and back (unmount + mount of all rows).
import * as React from "react";
import * as TestRenderer from "react-test-renderer";
const now = () => performance.now();
const phases: Record<string, number> = {};
function phase(name: string, t0: number): void { phases[name] = Math.round((now() - t0) * 10) / 10; }
function rng(seed: number): () => number { // mulberry32: same data on every engine
  let a = seed >>> 0;
  return function () {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
function done(bench: string, check: number): void { console.log("BENCH " + JSON.stringify({ bench: bench, phases: phases, check: String(check) })); }
function hashStr(s: string, h0?: number): number {
  let h = h0 === undefined ? 0x811c9dc5 : h0;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  return h >>> 0;
}
const WORDS = [
  "the", "list", "server", "effect", "fiber", "render", "message", "provider", "react", "layer", "commit",
  "worker", "token", "stream", "checkpoint", "session", "agent", "query", "cache", "terminal", "diff", "branch",
  "file", "path", "index", "state", "event", "snapshot", "turn", "model", "review", "patch", "result", "error",
];
// Markdown-ish assistant text: paragraphs, `inline code`, **bold**, lists and ``` fenced code blocks.
function makeMessageText(r: () => number, i: number): string {
  const parts: string[] = [];
  const paras = 1 + Math.floor(r() * 4);
  for (let p = 0; p < paras; p++) {
    const words = 8 + Math.floor(r() * 40);
    let line = "";
    for (let w = 0; w < words; w++) {
      const word = WORDS[Math.floor(r() * WORDS.length)];
      const k = r();
      if (k < 0.06) line += "`" + word + "()` ";
      else if (k < 0.09) line += "**" + word + "** ";
      else line += word + " ";
    }
    parts.push(line.trim() + ".");
    if (r() < 0.3) parts.push("- item " + i + " " + WORDS[p % WORDS.length] + "\n- second <b>& \"quoted\"</b>");
    if (r() < 0.25) {
      parts.push("```ts\nconst x" + i + " = await store.load(\"" + WORDS[i % WORDS.length] + "\");\nif (x" + i +
        ".ok) { render(x" + i + ".value); }\n```");
    }
  }
  return parts.join("\n\n");
}
const h = React.createElement;

interface Msg {
  id: string;
  role: string;
  text: string;
  createdAt: number;
}

function escapeHtml(s: string): string {
  let out = "";
  for (let i = 0; i < s.length; i++) {
    const c = s.charCodeAt(i);
    if (c === 38) out += "&amp;";
    else if (c === 60) out += "&lt;";
    else if (c === 62) out += "&gt;";
    else if (c === 34) out += "&quot;";
    else out += s[i];
  }
  return out;
}

function inline(line: string, key: string): any[] {
  const out: any[] = [];
  const re = /(`[^`]+`)|(\*\*[^*]+\*\*)/g;
  let last = 0;
  let m: RegExpExecArray | null;
  let k = 0;
  while ((m = re.exec(line)) !== null) {
    if (m.index > last) out.push(escapeHtml(line.slice(last, m.index)));
    const tok = m[0];
    if (tok.charCodeAt(0) === 96) out.push(h("code", { key: key + "c" + k++ }, tok.slice(1, -1)));
    else out.push(h("strong", { key: key + "b" + k++ }, tok.slice(2, -2)));
    last = m.index + tok.length;
  }
  if (last < line.length) out.push(escapeHtml(line.slice(last)));
  return out;
}

function renderMarkdown(text: string): any[] {
  const blocks = text.split("\n\n");
  const out: any[] = [];
  for (let b = 0; b < blocks.length; b++) {
    const block = blocks[b];
    if (block.startsWith("```")) {
      const lines = block.split("\n");
      const lang = lines[0].slice(3);
      out.push(h("pre", { key: "p" + b, "data-lang": lang }, h("code", null, lines.slice(1, -1).join("\n"))));
    } else if (block.startsWith("- ")) {
      const items = block.split("\n").map((l, i) => h("li", { key: "i" + i }, inline(l.slice(2), "l" + i)));
      out.push(h("ul", { key: "u" + b }, items));
    } else {
      out.push(h("p", { key: "q" + b }, inline(block, "q" + b)));
    }
  }
  return out;
}

function MessageRow(props: { msg: Msg; selected: boolean }) {
  const msg = props.msg;
  const body = React.useMemo(() => renderMarkdown(msg.text), [msg.text]);
  const [expanded] = React.useState(false);
  const time = React.useMemo(() => new Date(msg.createdAt).toISOString().slice(11, 19), [msg.createdAt]);
  return h(
    "div",
    { className: props.selected ? "row row-selected" : "row", "data-role": msg.role, "data-expanded": expanded },
    h("div", { className: "meta" }, h("span", { className: "role" }, msg.role), h("time", null, time)),
    h("div", { className: "body" }, body),
  );
}
const MemoRow = React.memo(MessageRow);

function Timeline(props: { threadId: string; messages: Msg[]; selected: number }) {
  const count = props.messages.length;
  const header = React.useMemo(() => "Thread " + props.threadId + " (" + count + " messages)", [props.threadId, count]);
  return h(
    "section",
    { className: "timeline" },
    h("header", null, header),
    props.messages.map((m, i) => h(MemoRow, { key: m.id, msg: m, selected: i === props.selected })),
  );
}

function makeThread(seed: number, n: number): Msg[] {
  const r = rng(seed);
  const out: Msg[] = [];
  for (let i = 0; i < n; i++) {
    out.push({ id: "m" + seed + "-" + i, role: i % 2 === 0 ? "user" : "assistant", text: makeMessageText(r, i), createdAt: 1763400000000 + i * 1000 });
  }
  return out;
}

function digest(node: any, hh: number): number {
  if (node === null || node === undefined) return hh;
  if (typeof node === "string") return hashStr(node, hh);
  if (Array.isArray(node)) {
    for (const c of node) hh = digest(c, hh);
    return hh;
  }
  hh = hashStr(node.type, hh);
  return digest(node.children, hh);
}

const N = 240; const SN = Number(process.argv[2]); const KN = Number(process.argv[3]);
const threadA = makeThread(1, N);
const threadB = makeThread(2, N);
const root: any = (TestRenderer as any).create(null);
const flush = (el: any) => root.unstable_flushSync(() => root.update(el));

let t = now();
flush(h(Timeline, { threadId: "A", messages: threadA, selected: 0 }));
phase("mount", t);
let hh = digest(root.toJSON(), 0);

// streaming: append a message and edit the last one, 100 times (each re-render reconciles 240+ keyed rows)
t = now();
let cur = threadA;
for (let s = 0; s < SN; s++) {
  const next = cur.slice();
  const last = next[next.length - 1];
  next[next.length - 1] = { id: last.id, role: last.role, text: last.text + " more " + s, createdAt: last.createdAt };
  if (s % 4 === 0) next.push({ id: "s" + s, role: "assistant", text: "streamed `chunk` " + s, createdAt: 1763500000000 + s });
  cur = next;
  flush(h(Timeline, { threadId: "A", messages: cur, selected: s % 7 }));
}
phase("stream_updates", t);
hh = digest(root.toJSON(), hh);

// switch to another 240-message thread (new keys: unmount + mount) and back
t = now();
for (let k = 0; k < KN; k++) {
  flush(h(Timeline, { threadId: "B", messages: threadB, selected: 3 + k }));
  hh = digest(root.toJSON(), hh);
  flush(h(Timeline, { threadId: "A", messages: cur, selected: 1 + k }));
}
phase("switch_x5", t);
hh = digest(root.toJSON(), hh);
done("react-reconcile-240", hh);
