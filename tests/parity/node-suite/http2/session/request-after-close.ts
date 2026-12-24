// request() on a client session that has closed gives a stream that fails, also
// inside the session's 'close' listener, and sends nothing on another session.
import * as http2 from "node:http2";

const server: any = http2.createServer();
const paths: string[] = [];
server.on("stream", (stream: any, headers: any) => {
  paths.push(headers[":path"]);
  stream.respond({ ":status": 200 });
  stream.end("ok");
});
await new Promise<void>((done) => server.listen(0, "127.0.0.1", () => done()));
const connect = () => http2.connect("http://127.0.0.1:" + server.address().port) as any;

const settled: Promise<void>[] = [];
function ask(session: any, name: string, method: string) {
  const stream = session.request({ ":method": method, ":path": "/" + name });
  console.log(name, method, typeof stream);
  stream.on("response", () => console.log(name, "response"));
  stream.on("error", (error: any) => console.log(name, method, error.name, error.code, error.message));
  settled.push(new Promise<void>((done) => {
    stream.on("close", () => { console.log(name, method, "close", stream.closed, stream.destroyed); done(); });
  }));
  stream.end(method === "POST" ? "body" : undefined);
}

const gone = connect();
await new Promise<void>((done) => {
  gone.on("close", () => {
    ask(gone, "in-listener", "POST");
    ask(gone, "in-listener", "GET");
    done();
  });
  gone.on("remoteSettings", () => gone.close());
});
const other = connect();
await new Promise<void>((done) => other.on("remoteSettings", () => done()));
ask(gone, "after", "POST");
ask(gone, "after", "GET");
await Promise.all(settled);

const live = other.request({ ":path": "/live" });
live.resume();
await new Promise<void>((done) => live.on("close", () => done()));
console.log("the server saw", paths.join(" "));
other.close();
server.close(() => console.log("closed"));
