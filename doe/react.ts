// N renders of a list of 200 rows with React's own renderToString.
import { createElement as h } from "react";
import { renderToString } from "react-dom/server";
const Row = ({ i }: any) => h("li", { className: "row", id: "r" + i }, h("a", { href: "/p/" + i, title: "t" + i }, "Item " + i), h("span", null, i * 2));
const App = () => h("main", null, h("h1", null, "List"), h("ul", null, Array.from({ length: 200 }, (_, i) => h(Row, { key: i, i }))));
const n = Number(process.env.N);
let bytes = 0, text = "";
for (let i = 0; i < n; i++) { text = renderToString(h(App)); bytes += text.length; }
let sum = 0;
for (let i = 0; i < text.length; i++) sum = (sum * 31 + text.charCodeAt(i)) % 1000003;
console.log(bytes, sum);
