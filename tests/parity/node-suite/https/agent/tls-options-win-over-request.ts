// Node layers an Agent's constructor options over the request's, so the Agent's
// `rejectUnauthorized`, `ca`, `checkServerIdentity` and `servername` decide
// (#17559). Certificates: ../../tls/fixtures/cause-certs.sh.
import https from "node:https";
import { readFileSync } from "node:fs";

const fixture = new URL("../../tls/fixtures/", import.meta.url);
const read = (name: string) => readFileSync(new URL(name, fixture), "utf8");
const key = read("localhost-key.pem");
const cert = read("cause-leaf.pem");
const ca = read("cause-ca.pem");
const other = read("localhost-cert.pem");
const accepts = () => undefined;
const refuses = () => Object.assign(new Error("refused"), { code: "E_REFUSED" });

const cases: [string, https.AgentOptions, https.RequestOptions][] = [
  ["agent rejects, request does not", { rejectUnauthorized: true }, { rejectUnauthorized: false }],
  ["agent does not reject, request does", { rejectUnauthorized: false }, { rejectUnauthorized: true }],
  ["agent trusts another ca", { ca: other }, { ca }],
  ["agent trusts the ca", { ca }, { ca: other }],
  ["agent refuses the identity", { ca, checkServerIdentity: refuses }, { checkServerIdentity: accepts }],
  ["agent accepts the identity", { ca, checkServerIdentity: accepts }, { checkServerIdentity: refuses }],
  ["agent names another server", { ca, servername: "example.com" }, { servername: "localhost" }],
  ["agent names the server", { ca, servername: "localhost" }, { servername: "example.com" }],
  ["only the request has options", {}, { ca, servername: "localhost" }],
  ["only the agent has options", { ca, servername: "localhost" }, {}],
];

const server = https.createServer({ key, cert }, (_req, res) => res.end("ok"));
server.on("tlsClientError", () => {});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
const port = (server.address() as any).port;
for (const [label, agentOptions, requestOptions] of cases) {
  const agent = new https.Agent(agentOptions);
  const outcome = await new Promise<string>((resolve) => {
    const req = https.get({ host: "127.0.0.1", port, agent, ...requestOptions }, (res) => {
      resolve(`status ${res.statusCode}`);
      res.resume();
    });
    req.on("error", (e: any) => resolve(`error ${e.code}`));
  });
  console.log(`${label}: ${outcome}`);
  agent.destroy();
}
server.close();
