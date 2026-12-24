// A server lets go of a closed session. Each one here holds 2 MB, and all of
// them together 600 MB.
import * as http2 from "node:http2";

const server: any = http2.createServer();
let kept: any;
let stream: any;
server.on("session", (session: any) => {
  const held = Buffer.alloc(2 * 1024 * 1024, 1);
  kept ??= session;
  session.on("close", () => held[0]);
});
server.on("stream", (it: any) => {
  stream = it;
  it.respond({ ":status": 200 });
  it.end();
});

const visit = (request: boolean) =>
  new Promise<void>((done) => {
    const client: any = http2.connect("http://127.0.0.1:" + server.address().port);
    client.on("close", () => done());
    if (request) {
      client.request({ ":path": "/" }).on("close", () => client.close()).resume();
    } else {
      client.on("remoteSettings", () => client.close());
    }
  });

server.listen(0, "127.0.0.1", async () => {
  await visit(true);
  const before = process.memoryUsage().rss;
  for (let i = 0; i < 300; i++) await visit(false);
  const mb = (process.memoryUsage().rss - before) / 1024 / 1024;
  console.log("memory is bounded", mb < 300 || mb);
  console.log("a session the program holds", kept.closed, kept.destroyed, kept.type, kept.encrypted);
  console.log("its stream", stream.closed, stream.destroyed, stream.session);
  server.close(() => console.log("closed"));
});
