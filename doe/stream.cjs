// Streaming server rendering of a keyed list, half of it behind Suspense, `rounds` times (argument).
"use strict";
const React = require("react");
const { Writable } = require("node:stream");
const { renderToPipeableStream } = require("react-dom/server");
const h = React.createElement;
const rows = Array.from({ length: 200 }, (_, i) => ({ id: "m" + i, role: i & 1 ? "user" : "assistant", text: "row <" + i + "> & text " + i * 7 }));
function Row({ msg, selected }) {
  const label = React.useMemo(() => msg.role + ":dark", [msg.role]);
  return h("li", { className: selected ? "row on" : "row", "data-role": label },
    h("span", { className: "role" }, msg.role), h("p", { style: { color: "red", marginTop: 4 } }, msg.text, h("b", null, msg.id)));
}
function Late({ data, round }) { return h("ul", null, React.use(data).map((m, i) => h(Row, { key: m.id, msg: m, selected: i === round % 100 }))); }
function App({ round, data }) {
  return h("main", { id: "m" + round }, h("h1", null, "Round ", round),
    h("ul", null, rows.slice(0, 100).map((m, i) => h(Row, { key: m.id, msg: m, selected: i === round % 100 }))),
    h(React.Suspense, { fallback: h("p", null, "loading") }, h(Late, { data, round })));
}
const render = (round) => new Promise((done, fail) => {
  const parts = [];
  const out = new Writable({ write(c, _, cb) { parts.push(Buffer.from(c)); cb(); }, final(cb) { cb(); done(Buffer.concat(parts).toString()); } });
  const data = new Promise((r) => setImmediate(() => r(rows.slice(100))));
  const s = renderToPipeableStream(h(App, { round, data }), { onShellReady() { s.pipe(out); }, onError: fail });
});
(async () => {
  const rounds = Number(process.argv[2]); let sum = 0;
  for (let r = 0; r < rounds; r++) {
    const s = await render(r);
    for (let i = 0; i < s.length; i += 101) sum = (sum * 31 + s.charCodeAt(i)) | 0;
    sum += s.length;
  }
  console.log(rounds, sum);
})();
