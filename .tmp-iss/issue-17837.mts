import http from "node:http";
const server = http.createServer((q, r) => { if (q.url === "/hang") return; r.end(String(q.headers.connection)); });
let conns = 0; server.on("connection", () => conns++);
await new Promise<void>((r) => server.listen(0, "127.0.0.1", r));
const port = (server.address() as any).port;
const get = (o: any) => new Promise<string>((done) => { http.get({ host: "127.0.0.1", port, ...o }, (r) => { let s = ""; r.on("data", (d) => (s += d)); r.on("end", () => done(s)); }); });
const a1 = new http.Agent({ keepAlive: true }); let free = 0; a1.on("free", () => free++); await get({ agent: a1 }); await new Promise((r) => setTimeout(r, 30)); console.log("free events", free); a1.destroy();
await new Promise<void>((done) => { const q = http.get({ host: "127.0.0.1", port, path: "/hang", timeout: 50 }); q.on("timeout", () => q.destroy(new Error("mine"))); q.on("error", (e) => { console.log("timeout destroy", e.message); done(); }); });
console.log("connection header", await get({ agent: new http.Agent() }));
conns = 0; const a4 = new http.Agent({ maxSockets: 1 }); await Promise.all([1, 2, 3].map(() => get({ agent: a4 }))); console.log("queue connections", conns); a4.destroy();
conns = 0; for (let i = 0; i < 3; i++) await get({}); console.log("globalAgent connections", conns);
const c: any = new http.Agent(); c.note = 1; c.u = undefined; console.log("copy", { ...c }.note, (Object.assign({}, c) as any).note, "undefined own", "u" in c);
try { c.maxSockets = null; console.log("maxSockets", c.maxSockets); } catch (e: any) { console.log("maxSockets", e.code); }
try { http.get({ agent: {} as any }); } catch (e: any) { console.log(e.message); }
process.exit(0);
