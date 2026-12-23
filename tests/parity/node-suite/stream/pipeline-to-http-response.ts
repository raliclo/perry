// pipeline() with an http response or client request as its destination: the
// form node's documentation recommends for serving a file.
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { Readable, pipeline as withCallback } from "node:stream";
import { pipeline } from "node:stream/promises";
import zlib from "node:zlib";

const file = path.join(os.tmpdir(), `pipeline-to-http-response-${process.pid}.txt`);
fs.writeFileSync(file, "x".repeat(300_000));
const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
let outcome: (text: string) => void = () => {};
const routes: Record<string, (request: any, response: any) => unknown> = {
  "/file": (_request, response) => pipeline(fs.createReadStream(file), response),
  "/callback": (_request, response) =>
    void withCallback(fs.createReadStream(file), response, (error) =>
      outcome(error ? error.message : "no error"),
    ),
  "/gzip": (_request, response) =>
    pipeline(fs.createReadStream(file), zlib.createGzip(), response),
  "/array": (_request, response) => pipeline(["one ", "two"], response),
  "/generator": (_request, response) =>
    pipeline(async function* () { yield "one "; await wait(3); yield "two"; }, response),
  "/function": (_request, response) =>
    pipeline(fs.createReadStream(file), async function* (source: any) { yield* source; }, response),
  "/echo": (request, response) => pipeline(request, response),
  "/missing": async (_request, response) => {
    await pipeline(fs.createReadStream(file + ".missing"), response).catch((error) =>
      outcome(`${error.code} destroyed ${response.destroyed}`),
    );
  },
  "/endless": async (_request, response) => {
    const source = new Readable({ read() { setTimeout(() => this.push("x".repeat(9000)), 1); } });
    await pipeline(source, response).catch((error) =>
      outcome(`${error.code} source destroyed ${source.destroyed}`),
    );
  },
};
const server = http.createServer(async (request, response) => {
  try {
    await routes[request.url!](request, response);
  } catch (error: any) {
    console.log("handler", error.code, error.message);
    response.destroy();
  }
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
const port = (server.address() as any).port;
const open = (route: string) =>
  new Promise<http.IncomingMessage>((resolve, reject) => {
    http.get({ host: "127.0.0.1", port, path: route, agent: false }, resolve).on("error", reject);
  });
const read = async (source: Readable) => {
  let text = "";
  source.on("data", (chunk) => (text += chunk));
  await new Promise((resolve) => source.on("end", resolve));
  return text;
};

console.log("file", (await read(await open("/file"))).length);
const said = new Promise<string>((resolve) => (outcome = resolve));
console.log("callback", (await read(await open("/callback"))).length, await said);
console.log("gzip", (await read((await open("/gzip")).pipe(zlib.createGunzip()))).length);
for (const route of ["/array", "/generator"]) console.log(route, await read(await open(route)));
console.log("function", (await read(await open("/function"))).length);
const missing = new Promise<string>((resolve) => (outcome = resolve));
await open("/missing").catch((error) => console.log("client", error.code));
console.log("missing", await missing);
const endless = new Promise<string>((resolve) => (outcome = resolve));
const response = await open("/endless");
response.on("error", () => {});
response.once("data", () => response.destroy());
console.log("client leaves", await endless);

const echoed = await new Promise<string>((resolve) => {
  const request = http.request({ host: "127.0.0.1", port, path: "/echo", method: "POST" }, (answer) =>
    resolve(read(answer)),
  );
  pipeline(Readable.from(["in ", "two parts"]), request).then(() => console.log("request sent"));
});
console.log("echo", echoed);
fs.rmSync(file);
server.close();
process.exit(0);
