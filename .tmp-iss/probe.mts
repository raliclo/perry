import tls from "node:tls";
import https from "node:https";
import { readFileSync } from "node:fs";
const dir = process.env.CERTS!;
const read = (n: string) => readFileSync(`${dir}/${n}.pem`, "utf8");
const key = readFileSync(`${dir}/L.key`, "utf8");
// label: ca list ; chain ; options
const S: [string, string, any?][] = [
  ["root", "leaf"], ["root", "leafint"], ["root", "leafint int"], ["root", "leafint int root"],
  ["int", "leafint int"], ["int", "leafint"], ["int", "leafint int root"],
  ["int", "leafint int", { allowPartialTrustChain: true }], ["int", "leafint", { allowPartialTrustChain: true }],
  ["int root", "leafint"], ["root int", "leafint"], ["int root", "leafint int"],
  ["leaf", "leaf"], ["leaf", "leaf", { allowPartialTrustChain: true }], ["leaf root", "leaf"],
  ["leafca", "leafca"], ["root", "leafca"], ["leafca", "leafca", { allowPartialTrustChain: true }], ["leafca root", "leafca"],
  ...["nosign","nosignds","notca","nobc","oldroot","ekuclient","ekuserver","critroot","noku","path0"].map((n) => [n, "leaf-"+n] as [string,string]),
  ["path0", "leafpath0 intpath0"],
  ...["inosign","inotca","inobc","iold","iekuclient","icrit","inc"].map((n) => ["root", "leaf-"+n+" "+n] as [string,string]),
  ...["inosign","iold"].map((n) => ["root "+n, "leaf-"+n] as [string,string]),
  ...["lku-crl","lku-ds","lku-nr","lcrit","leku","lekuany","laki"].map((n) => ["root", n] as [string,string]),
  ["root","cnonly"],["root","cnother"],["root","cnwild",{servername:"a.example.com"}],["root","cnwild",{servername:"a.b.example.com"}],
  ["root","cnwildtld",{servername:"foo.com"}],["root","sanwildtld",{servername:"foo.com"}],["root","sanwild",{servername:"a.example.com"}],
  ["root","sanwild",{servername:"A.Example.com"}],["root","sanpart",{servername:"foo.example.com"}],["root","sanpart",{servername:"goo.example.com"}],
  ["root","sanipcn"],["root","saniponly"],["root","sanemailcn"],["root","sanuricn"],
  ...["ss-ca","ss-ee","ss-nobc","ss-ds","ss-cads","ss-caku","ss-old","ss-caold","ss-eku","ss-caeku","ss-cacrit"].map((n) => [n, n] as [string,string]),
  ["newroot","leafn nint"],["newroot","leafn nint cross"],["newroot","leafn nint crossold"],["newroot","leafn nint crossold oldroot"],["newroot", "leafn nint crossexp"],
  ["root","leafn nint cross"],["root newroot","leafn nint cross"],["oldroot","leafn nint crossold"],["oldroot newroot","leafn nint crossold"],["cross","leafn nint"],["cross root","leafn nint"],
  ["crossexp root newroot","leafn nint"],["crossold newroot","leafn nint"],
  ["rootexp","leaf"],["rootexp root","leaf"],["root rootexp","leaf"],["intexp root","leafint int"],["root","leafint intexp int"],["root","leafint intexp"],
  ["rootfake","leaf"],["rootfakenoid","leaf"],["rootfakenoid root","leaf"],["rootfake root","leaf"],["rootski","leaf"],
  ["","leaf"],["","leafint int"],["","leaf root"],["", "lku-crl"], ["", "leku"], ["", "leaf-iold iold"], ["", "leaf-inosign inosign"],
];
const only = process.env.ONLY;
const listen = (s: any) => new Promise<number>((r) => s.listen(0, "127.0.0.1", () => r(s.address().port)));
for (const [ca, chain, extra] of S) {
  const cert = chain.split(" ").map(read).join("");
  const cas = ca ? ca.split(" ").map(read) : [];
  const out: string[] = [];
  for (const rejectUnauthorized of [true, false]) {
    const o: any = { host: "127.0.0.1", servername: "localhost", rejectUnauthorized, ...(ca ? { ca: cas } : {}), ...extra };
    const s = tls.createServer({ key, cert }, (c: any) => { c.on("error", () => {}); c.end(); });
    s.on("tlsClientError", () => {});
    const port = await listen(s);
    out.push(await new Promise<string>((r) => {
      const c = tls.connect({ ...o, port });
      c.on("secureConnect", () => { r(c.authorized ? "ok" : "no:" + c.authorizationError); c.destroy(); });
      c.on("error", (e: any) => r("ERR " + e.code));
    }));
    s.close();
    const w = https.createServer({ key, cert }, (_q: any, res: any) => res.end("x"));
    w.on("tlsClientError", () => {});
    const wp = await listen(w);
    out.push(await new Promise<string>((r) => {
      const q = https.get({ ...o, port: wp, agent: false }, (res: any) => { r(res.socket.authorized ? "ok" : "no:" + res.socket.authorizationError); res.resume(); });
      q.on("error", (e: any) => r("ERR " + e.code));
    }));
    w.close();
  }
  console.log(`[${ca}] <- ${chain}${extra ? " " + JSON.stringify(extra) : ""} | ${out[0]} | ${out[1]} | ${out[2]} | ${out[3]}`);
}
