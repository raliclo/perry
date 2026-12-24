// The methods of a server response that return `this` can be chained, on HTTP/1
// and on HTTP/2, whatever type the handler gives the response.
import http, { type IncomingMessage, type ServerResponse } from "node:http";
import http2 from "node:http2";

const text = new Map([["x-map", "m"]]);

async function http1(name: string, handler: any): Promise<void> {
  const server = http.createServer(handler);
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", () => done()));
  const { port } = server.address() as any;
  await new Promise<void>((done) => {
    http.get({ host: "127.0.0.1", port, agent: false }, (response) => {
      let body = "";
      response.on("data", (chunk) => (body += chunk));
      response.on("end", () => {
        const { headers } = response;
        console.log("http1", name, response.statusCode, body, headers["x-a"], headers["x-b"], headers["x-map"]);
        done();
      });
    });
  });
  await new Promise((done) => server.close(done));
}
async function h2(name: string, handler: any): Promise<void> {
  const server = http2.createServer(handler);
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", () => done()));
  const { port } = server.address() as any;
  const client = http2.connect(`http://127.0.0.1:${port}`);
  await new Promise<void>((done) => {
    const request = client.request({ ":path": "/" });
    let status: any, headers: any;
    let body = "";
    request.on("response", (h) => { headers = h; status = h[":status"]; });
    request.on("data", (chunk) => (body += chunk));
    request.on("close", () => {
      console.log("http2", name, status, body, headers["x-a"], headers["x-b"]);
      done();
    });
    request.end();
  });
  client.close();
  await new Promise((done) => server.close(done));
}

await http1("setHeader", (req: IncomingMessage, res: ServerResponse) => {
  res.setHeader("x-a", "1").setHeader("x-b", "2").end("text");
});
await http1("appendHeader", (req: IncomingMessage, res: ServerResponse) => {
  res.appendHeader("x-a", "1").appendHeader("x-a", "2").end("text");
});
await http1("setHeaders", (req: IncomingMessage, res: ServerResponse) => {
  res.setHeaders(text).end("text");
});
await http1("setTimeout", (req: IncomingMessage, res: ServerResponse) => {
  res.setTimeout(0).end("text");
});
await http1("writeHead", (req: IncomingMessage, res: ServerResponse) => {
  res.writeHead(201, { "x-a": "1" }).end("text");
});
await http1("writeHead with a message", (req: IncomingMessage, res: ServerResponse) => {
  res.writeHead(202, "Taken", { "x-a": "1" }).end("text");
});
await http1("every one", (req: IncomingMessage, res: ServerResponse) => {
  const last = res.setTimeout(0).setHeader("x-a", "1").appendHeader("x-b", "2").setHeaders(text).writeHead(203);
  last.end(String(last === res));
});
await http1("untyped", (req: any, res: any) => {
  const last = res.setTimeout(0).setHeader("x-a", "1").appendHeader("x-b", "2").setHeaders(text).writeHead(203);
  last.end(String(last === res));
});

// On HTTP/2 only `writeHead()` returns the response.
await h2("writeHead", (req: IncomingMessage, res: ServerResponse) => {
  res.writeHead(200).end("text");
});
await h2("writeHead with headers", (req: IncomingMessage, res: ServerResponse) => {
  res.setHeader("x-b", "2");
  res.writeHead(201, { "x-a": "1" }).end("text");
});
await h2("writeHead kept", (req: IncomingMessage, res: ServerResponse) => {
  const kept = res.writeHead(202);
  setImmediate(() => kept.end(String(kept === res)));
});
await h2("untyped", (req: any, res: any) => {
  const last = res.writeHead(203);
  last.end(String(last === res));
});
await h2("inferred", (req, res) => {
  res.writeHead(204).end();
});
