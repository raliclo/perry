// #10670: a client IncomingMessage reached only through `any` -- the shape an
// npm package has after type stripping -- exposes `pipe` as a function, returns
// the destination from `res.pipe(dest)`, and delivers the body into it. The
// gap lane runs this case without auto-optimize and the full-tier parity job
// runs it with auto-optimize, the two modes the issue names.
import * as http from "node:http";
import { Writable } from "node:stream";

function pipeInto(response: any, dest: any): any {
  return response.pipe(dest);
}

const server = http.createServer((_req, res) => {
  res.end("hello-pipe\n");
});
server.listen(0, "127.0.0.1", () => {
  const port = (server.address() as any).port;
  const get: any = (http as any).get;
  get(`http://127.0.0.1:${port}/`, (res: any) => {
    console.log("typeof pipe:", typeof res.pipe);
    const chunks: string[] = [];
    const sink: any = new Writable({
      write(chunk: any, _encoding: any, callback: any) {
        chunks.push(String(chunk));
        callback();
      },
    });
    sink.on("finish", () => {
      console.log("piped:", JSON.stringify(chunks.join("")));
      server.close();
    });
    const returned = pipeInto(res, sink);
    console.log("pipe returns destination:", returned === sink);
  }).on("error", (e: any) => {
    console.log("error:", e && e.message);
    server.close();
  });
});
