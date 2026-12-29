import { readFileSync } from "node:fs";
import https from "node:https";
import tls from "node:tls";

// KIND tls or https; CALLBACKS none or both. Prints its port, then answers
// "log\n" on stdin with how often each callback was asked, and ends on "quit\n".
const read = (name: string) => readFileSync(`${process.env.FIXTURES}/${name}.pem`);
const key = read("localhost-key");
const other = tls.createSecureContext({ key, cert: read("api-local-cert") });
let names = 0;
let protocols = 0;
const options: any = { key, cert: read("localhost-cert") };
if (process.env.CALLBACKS === "both") {
  options.SNICallback = (_name: string, answer: any) => {
    names++;
    answer(null, other);
  };
  options.ALPNCallback = (given: any) => {
    protocols++;
    return given.protocols[1];
  };
}
const body = "x".repeat(1000);
const server: any = process.env.KIND === "tls"
  ? tls.createServer(options, (socket) => {
    socket.on("error", () => {});
    socket.on("data", () => socket.write(body));
    socket.on("end", () => socket.end());
  })
  : https.createServer(options, (_, response) => response.end(body));
server.keepAliveTimeout = 0;
server.listen(0, "127.0.0.1", () => console.log("PORT " + server.address().port));
process.stdin.on("data", (text) => {
  if (String(text).includes("log")) console.log(`LOG ${names} ${protocols}`);
  if (String(text).includes("quit")) process.exit(0);
});
