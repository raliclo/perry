// A small server: a kept cache of rendered pages, many objects per
// request, a timer every 4 s that moves an item, builds an object over the
// whole list and runs small objects over it.
import * as http from "node:http";
type Item = { id: number; name: string; tags: string[]; at: number };
const waiting: Item[] = [], done: Item[] = [];
for (let i = 0; i < 400; i++) waiting.push({ id: i, name: "item " + i, tags: ["a" + (i % 7), "b" + (i % 5)], at: i });
const cache = new Map<string, string>();
let n = 0, seq = 400;
function render(id: number): string {
  const rows = [...waiting, ...done].map((x) => ({ ...x, label: `${x.name} (${x.tags.join(", ")})` }));
  let out = "<!doctype html><h1>" + id + "</h1><table>";
  for (const r of rows) out += `<tr><td>${r.id}</td><td>${r.label}</td><td>${r.at}</td></tr>`;
  return out + "</table>";
}
const srv = http.createServer((req, res) => {
  n++;
  const url = new URL(req.url ?? "/", "http://x");
  const id = Number(url.pathname.slice(2)) || 0;
  if (url.pathname === "/mem") { res.end(JSON.stringify(process.memoryUsage())); return; }
  let page = cache.get(url.pathname);
  if (!page || n % 3 === 0) { page = render(id); cache.set(url.pathname, page); if (cache.size > 100) cache.delete(cache.keys().next().value as string); }
  const parts: string[] = [];
  for (let i = 0; i < 200; i++) parts.push(JSON.stringify({ i, url: url.pathname, h: Object.keys(req.headers).length }));
  res.setHeader("content-type", "text/html");
  res.end(page + "<!--" + parts.join("").length + "-->");
});
srv.listen(Number(process.env.PORT));
setInterval(() => {
  const x = waiting.shift(); if (x) done.push(x);
  if (done.length > 200) waiting.push({ ...(done.shift() as Item), id: seq++ });
  const state = { waiting: waiting.map((w) => ({ ...w })), done: done.map((d) => ({ ...d })), at: Date.now() };
  let sum = 0;
  for (const w of state.waiting) sum += JSON.stringify(w).length;
  if (sum < 0) console.log(sum);
}, 4000);
