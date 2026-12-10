// #10670: a client response reached through `any` (the shape an npm package
// has after type stripping) pipes into a Writable and delivers the body.
import * as http from "node:http";
import { Writable } from "node:stream";

const server = http.createServer((_req, res) => {
  res.end("hello-pipe\n");
});
await new Promise<void>((resolve, reject) => {
  server.once("error", reject);
  server.listen(0, "127.0.0.1", resolve);
});
const port = (server.address() as any).port;
const get: any = (http as any).get;
const body = await new Promise<string>((resolve, reject) => {
  get(`http://127.0.0.1:${port}/`, (res: any) => {
    const chunks: string[] = [];
    const sink: any = new Writable({
      write(chunk: any, _encoding: any, callback: any) {
        chunks.push(String(chunk));
        callback();
      },
    });
    const r: any = res;
    const returned = r.pipe(sink);
    console.log("pipe returns destination:", returned === sink);
    sink.on("finish", () => resolve(chunks.join("")));
  }).on("error", reject);
});
console.log("piped:", JSON.stringify(body));
await new Promise<void>((resolve) => server.close(() => resolve()));
