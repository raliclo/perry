// Server rendering of a keyed list with react-dom/server, `rounds` times (argument).
"use strict";
const React = require("react");
const { renderToString } = require("react-dom/server");
const h = React.createElement;
const rows = Array.from({ length: 200 }, (_, i) => ({ id: "m" + i, role: i & 1 ? "user" : "assistant", text: "row <" + i + "> & text " + i * 7 }));
const Theme = React.createContext("light");
function Row({ msg, selected }) {
  const theme = React.useContext(Theme);
  const label = React.useMemo(() => msg.role + ":" + theme, [msg.role, theme]);
  const [open] = React.useState(false);
  return h("li", { className: selected ? "row on" : "row", "data-role": label, "data-open": open },
    h("span", { className: "role" }, msg.role), h("p", { style: { color: "red", marginTop: 4 } }, msg.text, h("b", null, msg.id)));
}
const Memo = React.memo(Row);
function App({ round }) {
  return h(Theme.Provider, { value: "dark" }, h("main", { id: "m" + round },
    h("h1", null, "Round ", round), h("ul", null, rows.map((m, i) => h(Memo, { key: m.id, msg: m, selected: i === round % 200 })))));
}
const rounds = Number(process.argv[2]);
let sum = 0;
for (let r = 0; r < rounds; r++) {
  const s = renderToString(h(App, { round: r }));
  for (let i = 0; i < s.length; i += 101) sum = (sum * 31 + s.charCodeAt(i)) | 0;
  sum += s.length;
}
console.log(rounds, sum);
