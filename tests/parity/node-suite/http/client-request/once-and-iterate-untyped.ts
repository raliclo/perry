// `events.once()` on a client request and its response, and `for await` over a
// response whose type the compiler does not know.
import { once } from "node:events";
import http from "node:http";

const server = http.createServer((request, response) => {
  if (request.url === "/slow") return;
  response.write("one ");
  setTimeout(() => response.end("two"), 5);
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
const { port } = server.address() as any;
const open = (path = "/") => http.get({ host: "127.0.0.1", port, path, agent: false });

const [response] = await once(open(), "response");
console.log(response.statusCode);
response.resume();
console.log(await once(response, "end"));

const read = async (source: any) => {
  let text = "";
  for await (const chunk of source) text += chunk;
  return text;
};
console.log(await read((await once(open(), "response"))[0]));
const typed = await new Promise<http.IncomingMessage>((resolve) => open().on("response", resolve));
console.log(await read(typed));
const partly = (await once(open(), "response"))[0];
for await (const chunk of partly as any) {
  console.log(String(chunk));
  break;
}

const failing = http.get({ host: "127.0.0.1", port: 1, agent: false });
await once(failing, "response").catch((error) => console.log(error.code));
const slow = open("/slow");
slow.on("error", () => {});
const signal = AbortSignal.timeout(5);
await once(slow, "response", { signal }).catch((error) => console.log(error.name));
slow.destroy();
await once({} as any, "x").catch((error) => console.log(error.code));
await once(new Headers() as any, "x").catch((error) => console.log(error.code));
server.close();
process.exit(0);
