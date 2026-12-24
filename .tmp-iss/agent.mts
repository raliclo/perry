import https from "node:https"; import tls from "node:tls"; import { readFileSync } from "node:fs";
const read = (n: string) => readFileSync(`${process.env.CERTS}/${n}`, "utf8");
const key = read("L.key"), cert = read("leaf.pem"), root = read("root.pem"), other = read("newroot.pem"), int = read("int.pem");
const yes = () => undefined, no = () => Object.assign(new Error("no"), { code: "E_NO" });
const cases: [string, any, any][] = [
  ["reject: agent true, request false", { rejectUnauthorized: true }, { rejectUnauthorized: false }],
  ["reject: agent false, request true", { rejectUnauthorized: false }, { rejectUnauthorized: true }],
  ["ca: agent other, request root", { ca: other }, { ca: root }],
  ["ca: agent root, request other", { ca: root }, { ca: other }],
  ["identity: agent no, request yes", { ca: root, checkServerIdentity: no }, { checkServerIdentity: yes }],
  ["identity: agent yes, request no", { ca: root, checkServerIdentity: yes }, { checkServerIdentity: no }],
  ["servername: agent x, request localhost", { ca: root, servername: "x.example" }, { servername: "localhost" }],
  ["servername: agent localhost, request x", { ca: root, servername: "localhost" }, { servername: "x.example" }],
  ["request only", {}, { ca: root }], ["agent only", { ca: root }, {}],
];
for (const [label, a, r] of cases) {
  const s = https.createServer({ key, cert }, (q: any, res: any) => res.end(String(q.socket.servername)));
  s.on("tlsClientError", () => {});
  await new Promise<void>((k) => s.listen(0, "127.0.0.1", k));
  const agent = new https.Agent(a);
  console.log(label, "|", await new Promise((k) => {
    https.get({ host: "localhost", family: 4, port: (s.address() as any).port, agent, ...r }, (res: any) => { let b = ""; res.on("data", (d: any) => b += d); res.on("end", () => k(`${res.socket?.authorized ?? "?"} ${b}`)); }).on("error", (e: any) => k("ERR " + e.code));
  }));
  agent.destroy(); s.close();
}
for (const [label, o] of [["partial 1", { allowPartialTrustChain: 1 }], ["partial 'x'", { allowPartialTrustChain: "x" }], ["partial ctx", { secureContext: tls.createSecureContext({ ca: int, allowPartialTrustChain: true } as any) }]] as [string, any][]) {
  const s = tls.createServer({ key, cert: read("leafint.pem") }, (c: any) => { c.on("error", () => {}); c.end(); });
  await new Promise<void>((k) => s.listen(0, "127.0.0.1", k));
  console.log(label, "|", await new Promise((k) => { try { const c = tls.connect({ port: (s.address() as any).port, host: "127.0.0.1", servername: "localhost", ca: int, ...o }, () => { k("ok"); c.destroy(); }); c.on("error", (e: any) => k("ERR " + e.code)); } catch (e: any) { k("throws " + e.code); } }));
  s.close();
}
