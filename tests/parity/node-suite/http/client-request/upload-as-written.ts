// What write() takes reaches the server before end(), and what destroy() does
// to a request that has not ended.
import http from "node:http";
import net from "node:net";

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
let arrived: (text: string) => void = () => {};
const nextChunk = () => new Promise<string>((resolve) => (arrived = resolve));

const server = http.createServer((request, response) => {
  if (request.url === "/early") response.end("early");
  let bytes = 0;
  request.on("data", (chunk) => {
    bytes += chunk.length;
    arrived(chunk.length < 100 ? String(chunk) : `${chunk.length > 0}`);
  });
  request.on("error", (error: any) => console.log("server request", error.code));
  request.on("end", () => {
    const { "transfer-encoding": coding, "content-length": length } = request.headers;
    if (request.url === "/early") return arrived(`all ${bytes}`);
    response.end(`${request.method} ${bytes} ${coding} ${length}`);
  });
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
const port = (server.address() as any).port;
const open = (options: http.RequestOptions = {}) => {
  const request = http.request({ host: "127.0.0.1", port, method: "POST", ...options });
  const answer = new Promise<string>((resolve) => {
    request.on("response", (response) => {
      let text = "";
      response.on("data", (chunk) => (text += chunk)).on("end", () => resolve(text));
    });
    request.on("error", (error: any) => resolve(`error ${error.code} ${error.message}`));
  });
  return { request, answer };
};

{
  const { request, answer } = open();
  const first = nextChunk();
  request.write("one");
  console.log("before end", await first, request.writableEnded);
  const second = nextChunk();
  request.write("two");
  console.log("before end", await second);
  request.end("three");
  console.log(await answer);
}
{
  const { request, answer } = open();
  request.write("a");
  request.end("b");
  console.log("at once", await answer);
}
{
  const { request, answer } = open();
  request.end("whole");
  console.log("end only", await answer);
}
{
  const { request, answer } = open({ headers: { "Content-Length": "6" } });
  const first = nextChunk();
  request.write("abc");
  console.log("with a length", await first);
  request.end("def");
  console.log(await answer);
}
{
  const { request, answer } = open({ headers: { "Transfer-Encoding": "chunked" }, method: "PUT" });
  request.write("abc");
  await wait(5);
  request.end();
  console.log("chunked by the caller", await answer);
}
{
  const { request, answer } = open();
  request.flushHeaders();
  await wait(5);
  request.end("late");
  console.log("flushed", await answer);
}
{
  const { request, answer } = open();
  let calls = 0;
  for (let i = 0; i < 40; i++) {
    const more = request.write(Buffer.alloc(50_000, 97), () => calls++);
    if (!more) await new Promise<void>((resolve) => request.once("drain", resolve));
  }
  request.end();
  console.log("large", await answer, calls);
}
{
  // The response ends first; the server still gets the rest.
  const { request, answer } = open({ path: "/early" });
  request.write("12345");
  console.log(await answer);
  const all = new Promise<string>((resolve) => {
    arrived = (text) => text.startsWith("all") && resolve(text);
  });
  request.end("67890");
  console.log("after the response", await all);
}
{
  const { request, answer } = open({ createConnection: () => net.connect(port, "127.0.0.1") });
  const first = nextChunk();
  request.write("mine");
  console.log("the program's socket", await first);
  request.end("!");
  console.log(await answer);
}
{
  // One socket for all: a waiting request keeps what it was given.
  const agent = new http.Agent({ keepAlive: true, maxSockets: 1 });
  const requests = ["first", "second", "third"].map((text) => {
    const { request, answer } = open({ agent });
    request.write(text);
    return { request, answer };
  });
  for (const { request } of requests) {
    await wait(3);
    request.end("!");
  }
  for (const { answer } of requests) console.log("agent", await answer);
  agent.destroy();
}

// destroy() in each state: the events, and the error it reports.
const events = async (label: string, act: (request: http.ClientRequest) => unknown) => {
  const seen: string[] = [];
  const request = http.request({ host: "127.0.0.1", port, method: "POST" });
  request.on("error", (error: any) => seen.push(`error ${error.code} ${error.message}`));
  request.on("finish", () => seen.push("finish"));
  const closed = new Promise<void>((resolve) => request.on("close", resolve));
  await act(request);
  await closed;
  seen.push("close");
  console.log(label, seen.join(", "));
};
await events("destroy at once", (request) => request.destroy());
await events("destroy with an error", (request) => request.destroy(new Error("mine")));
await events("destroy after write", async (request) => {
  const first = nextChunk();
  request.write("part");
  console.log("arrived", await first);
  request.destroy();
});
{
  const request = http.request({ host: "127.0.0.1", port, method: "POST" });
  request.destroy();
  // A listener added after the call still gets the error.
  console.log(await new Promise((resolve) => request.on("error", (error: any) => resolve(error.code))));
}
{
  // The bytes on the wire: one chunk for each write.
  const raw = net.createServer((socket) => {
    let text = "";
    socket.on("data", (chunk) => {
      text += chunk;
      if (!text.endsWith("0\r\n\r\n")) return;
      console.log(JSON.stringify(text.slice(text.indexOf("\r\n\r\n") + 4)));
      socket.end("HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n");
    });
  });
  await new Promise<void>((resolve) => raw.listen(0, "127.0.0.1", resolve));
  const { request, answer } = open({ port: (raw.address() as any).port });
  request.write("ab");
  await wait(5);
  request.write("cde");
  await wait(5);
  request.end();
  await answer;
  raw.close();
}
server.close();
process.exit(0);
