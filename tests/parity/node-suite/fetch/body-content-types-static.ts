// The same for bodies whose type is known when compiling, and headers that name
// a Content-Type of their own.
import http from "node:http";
const s = http.createServer(async (q, r) => { const p: Buffer[] = []; for await (const c of q) p.push(c as Buffer); r.end(JSON.stringify([q.headers["content-type"]?.slice(0, 30) ?? null, Buffer.concat(p).length > 100 ? "long" : Buffer.concat(p).toString()])); });
await new Promise<void>((r) => s.listen(0, "127.0.0.1", () => r())); const url = `http://127.0.0.1:${(s.address() as any).port}/`;
const f = new FormData(); f.append("a", "b"); f.append("c", new Blob(["hello file"], { type: "text/x" }), "n");
const p = new URLSearchParams({ a: "1", b: "x y" }); const b = new Blob(["blob"], { type: "text/x" });
console.log("fetch params", await (await fetch(url, { method: "POST", body: p })).text());
console.log("fetch params headers", await (await fetch(url, { method: "POST", body: p, headers: { accept: "x" } })).text());
console.log("fetch own type", await (await fetch(url, { method: "POST", body: p, headers: { "Content-Type": "a/b" } })).text());
console.log("fetch blob", await (await fetch(url, { method: "POST", body: b })).text());
console.log("fetch form", await (await fetch(url, { method: "POST", body: f })).text());
console.log("fetch string", await (await fetch(url, { method: "POST", body: "s" })).text());
console.log("fetch bytes", await (await fetch(url, { method: "POST", body: new Uint8Array([65]) })).text());
const q1 = new Request(url, { method: "POST", body: p }), q2 = new Request(url, { method: "POST", body: b }), q3 = new Request(url, { method: "POST", body: f });
console.log("request", q1.headers.get("content-type"), await q1.text(), q2.headers.get("content-type"), await q2.text(), q3.headers.get("content-type")?.slice(0, 30), (await q3.text()).length > 100);
const r1 = new Response(p), r2 = new Response(b), r3 = new Response(f), r4 = new Response(p, { headers: { "content-type": "a/b" } });
console.log("response", r1.headers.get("content-type"), await r1.text(), r2.headers.get("content-type"), await r2.text(), r3.headers.get("content-type")?.slice(0, 30), (await r3.text()).length > 100, r4.headers.get("content-type"));
console.log("empty", new Response().headers.get("content-type"), new Response(null).headers.get("content-type"), new Response("").headers.get("content-type"), new Response(undefined).headers.get("content-type"));
const t = await new Response(new Blob(["x"], { type: "text/y" })).blob(); console.log("blob again", t.type, new Response("a").clone().headers.get("content-type"));
process.exit(0);
