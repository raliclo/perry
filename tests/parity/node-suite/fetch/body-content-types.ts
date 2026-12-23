// The Content-Type each kind of body brings with it, in fetch, Request and
// Response, and the bytes that arrive.
import http from "node:http";
const f = new FormData(); f.append("a", "b"); f.append("c", new Blob(["hello file"], { type: "text/x" }), "n");
const s = http.createServer(async (q, r) => { const p: Buffer[] = []; for await (const c of q) p.push(c as Buffer); r.end(JSON.stringify([q.headers["content-type"]?.slice(0, 30) ?? null, Buffer.concat(p).toString("latin1").slice(0, 400)])); });
await new Promise<void>((r) => s.listen(0, "127.0.0.1", () => r())); const url = `http://127.0.0.1:${(s.address() as any).port}/`;
const bodies: Record<string, any> = { string: "s", blob: new Blob(["b"], { type: "text/x" }), untyped: new Blob(["b"]), params: new URLSearchParams("a=1"), object: { a: 1 }, array: [1, 2], number: 5, bytes: Buffer.from("zz"), form: f };
const clean = (t: string) => t.replace(/-{4,}[\w-]*/g, "B").slice(0, 330);
for (const [n, body] of Object.entries(bodies)) {
  const one = async (l: string, g: () => any) => { try { const v = await g(); console.log(n, l, clean(String(v))); } catch (e: any) { console.log(n, l, "threw", e.name, e.message); } };
  await one("fetch", async () => (await fetch(url, { method: "POST", body })).text());
  await one("fetch(Request)", async () => (await fetch(new Request(url, { method: "POST", body }))).text());
  await one("Request", async () => { const q = new Request(url, { method: "POST", body }); return [q.headers.get("content-type")?.slice(0, 30), await q.text()]; });
  await one("Response", async () => { const q = new Response(body); return [q.headers.get("content-type")?.slice(0, 30), await q.text()]; });
}
process.exit(0);
