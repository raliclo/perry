import tls from "node:tls"; import https from "node:https";
const hosts = ["github.com", "www.google.com", "www.cloudflare.com", "valid-isrgrootx1.letsencrypt.org", "registry.npmjs.org", "www.microsoft.com", "www.amazon.com", "nodejs.org",
  "expired.badssl.com", "wrong.host.badssl.com", "self-signed.badssl.com", "untrusted-root.badssl.com", "incomplete-chain.badssl.com"];
for (const h of hosts) {
  const a = await new Promise((k) => { const c = tls.connect({ host: h, port: 443, servername: h }, () => { k("ok"); c.destroy(); }); c.on("error", (e: any) => k(e.code)); c.setTimeout(15000, () => { k("timeout"); c.destroy(); }); });
  const b = await new Promise((k) => { const q = https.get({ host: h, path: "/", agent: false }, (r) => { k("ok"); r.destroy(); }); q.on("error", (e: any) => k(e.code)); q.setTimeout(15000, () => { k("timeout"); q.destroy(); }); });
  console.log(h, a, b);
}
process.exit(0);
