// What write() takes on an http2 client request reaches the server, before
// end()'s own chunk.
import http2 from "node:http2";

const server = http2.createServer((request, response) => {
  let body = "";
  request.on("data", (chunk) => (body += chunk));
  request.on("end", () => response.end(`${request.method} [${body.length}] ${body.slice(0, 20)}`));
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
const client = http2.connect(`http://127.0.0.1:${(server.address() as any).port}`);

const exchange = (label: string, send: (stream: any) => void) =>
  new Promise<void>((resolve) => {
    const stream = client.request({ ":method": "POST", ":path": "/" });
    let text = "";
    stream.setEncoding("utf8");
    stream.on("data", (chunk: string) => (text += chunk));
    stream.on("end", () => {
      console.log(label, "|", text);
      resolve();
    });
    send(stream);
  });

await exchange("end", (stream) => stream.end("body"));
await exchange("write, end", (stream) => {
  console.log(typeof stream.write("body"));
  stream.end();
});
await exchange("write, end with a chunk", (stream) => {
  stream.write("one ");
  stream.write(Buffer.from("two "));
  stream.end("three");
});
await exchange("encodings", (stream) => {
  stream.write("626f", "hex");
  stream.end("ZHk=", "base64");
});
await exchange("callbacks", (stream) => {
  stream.write("bo", () => console.log("written"));
  stream.end("dy", "utf8", () => console.log("ended"));
});
await exchange("end with only a callback", (stream) => {
  stream.write("body");
  stream.end(() => console.log("ended"));
});
await exchange("in timed parts", (stream) => {
  stream.write("one ");
  setTimeout(() => stream.write("two "), 5);
  setTimeout(() => stream.end("three"), 10);
});
await exchange("large", (stream) => {
  for (let i = 0; i < 40; i++) stream.write("x".repeat(10_000));
  stream.end();
});
client.close();
server.close();
process.exit(0);
