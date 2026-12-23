// A server reads a POST body that arrives in two parts through ReadableStream.from(req) and Response.
import { createServer, request } from "node:http";

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const text = async (stream: any) => {
  const decoder = new TextDecoder();
  let all = "";
  for await (const part of stream) all += decoder.decode(part, { stream: true });
  return all;
};
const readers: Record<string, (req: any) => Promise<any>> = {
  from: (req) => text((ReadableStream as any).from(req)),
  response: (req) => new Response(req).json(),
  bodyOfResponse: (req) => text(new Response(req).body),
};
const server = createServer(async (req, res) => {
  try {
    res.end(JSON.stringify(await readers[req.url!.slice(1)](req)));
  } catch (e: any) {
    res.end(`${e.name} ${e.message}`);
  }
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
const port = (server.address() as any).port;

const post = (path: string) =>
  new Promise<string>((resolve, reject) => {
    const req = request({ port, path, host: "127.0.0.1", method: "POST" }, (res) => {
      let all = "";
      res.setEncoding("utf8");
      res.on("data", (part) => (all += part));
      res.on("end", () => resolve(all));
    });
    req.on("error", reject);
    req.write('{"first":1,');
    wait(20).then(() => req.end('"second":"稻"}'));
  });
for (const name of Object.keys(readers)) console.log(name, await post("/" + name));
server.close();
