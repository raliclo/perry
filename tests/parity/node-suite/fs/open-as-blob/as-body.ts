// A blob from fs.openAsBlob as a body, a Blob part, a form entry and an object
// URL gives the bytes of its file, or its read error.
import { openAsBlob, writeFileSync, unlinkSync } from "node:fs";
import { tmpdir } from "node:os"; import { join } from "node:path";
const file = join(tmpdir(), `as-body-${process.pid}.bin`);
writeFileSync(file, "hello file"); const b: any = await openAsBlob(file, { type: "text/x" });
const show = async (l: string, f: () => any) => { try { console.log(l, await f()); } catch (e: any) { console.log(l, "threw", e?.name, e?.message); } };
await show("Response", async () => { const r = new Response(b); return [r.headers.get("content-type"), await r.text()].join(" | "); });
await show("Response slice", async () => new Response(b.slice(6)).text());
await show("Blob", async () => { const x = new Blob([b, "+", b.slice(0, 5)]); return x.size + " " + (await x.text()); });
await show("File", async () => { const x = new File([b], "n"); return x.size + " " + (await x.text()); });
await show("Request", async () => { const r = new Request("http://a/", { method: "POST", body: b }); return [r.headers.get("content-type"), await r.text()].join(" | "); });
await show("FormData", async () => { const f = new FormData(); f.append("a", b); f.append("b", b, "name.txt"); const a: any = f.get("a"), c: any = f.get("b"); return [a?.constructor?.name, a?.name, a?.size, a?.type, await a?.text?.(), c?.name, await c?.text?.()].join(" "); });
await show("FormData body", async () => { const f = new FormData(); f.append("a", b, "n"); const t = await new Response(f).text(); return t.includes("hello file") + " " + t.includes("text/x"); });
await show("Response.blob", async () => { const x = await new Response(b).blob(); return x.size + " " + x.type; });
await show("URL", async () => { const u = URL.createObjectURL(b); const r = await fetch(u); return (await r.text()) + " " + r.headers.get("content-type"); });
await show("stream body", async () => new Response(b.stream()).text());
await show("instanceof", () => [b instanceof Blob, Object.prototype.toString.call(b)].join(" "));
writeFileSync(file, "changed now!"); await show("changed", async () => new Response(b).text()); await show("changed Blob", async () => new Blob([b]).text());
unlinkSync(file);
