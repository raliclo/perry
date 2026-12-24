// Leaving the loop over a client response that is still arriving, like
// `request.abort()`, ends the request and closes its connection.
import http from "node:http";
import net from "node:net";

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
let left: () => void = () => {};
const server = http.createServer((request, response) => {
  request.socket.on("close", () => left());
  response.write("a");
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve()));
const port = (server.address() as net.AddressInfo).port;
const agent = new http.Agent({ keepAlive: true });

const ways: Record<string, (request: any, response: any) => unknown> = {
  break: async (_request, response) => {
    for await (const _ of response) break;
  },
  throw: async (_request, response) => {
    try {
      for await (const _ of response) throw new Error("mine");
    } catch {}
  },
  "abort()": (request) => request.abort(),
  "abort() twice": (request) => {
    request.abort();
    request.abort();
  },
  "abort(), destroy()": (request) => {
    request.abort();
    request.destroy();
  },
  "destroy()": (request) => request.destroy(),
};
for (const [name, leave] of Object.entries(ways)) {
  const log: string[] = [];
  const gone = new Promise<string>((resolve) => (left = () => resolve("closed")));
  let request: any;
  const response = await new Promise<any>((resolve) => {
    request = http.get({ port, host: "127.0.0.1", agent }, resolve);
    for (const event of ["abort", "error", "close"])
      request.on(event, (error: any) => log.push(`request ${event} ${error?.code ?? ""}`.trim()));
  });
  for (const event of ["aborted", "error", "end", "close"])
    response.on(event, (error: any) => log.push(`response ${event} ${error?.code ?? ""}`.trim()));
  await leave(request, response);
  console.log(name, "| connection", await Promise.race([gone, wait(2000).then(() => "open")]));
  await wait(20);
  console.log(" ", log.join(", "));
  console.log(" ", response.destroyed, response.errored?.code, request.destroyed, request.aborted);
}
process.exit(0);
