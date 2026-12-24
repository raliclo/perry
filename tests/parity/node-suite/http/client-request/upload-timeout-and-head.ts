// `timeout` of a request that sends its body in parts counts from the last
// part, the first write fixes the head, and a turn makes one write of it.
import http from "node:http";
import net from "node:net";

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const server = http.createServer((request, response) => {
  let bytes = 0;
  request.on("data", (chunk) => (bytes += chunk.length));
  request.on("end", () => response.end(`${bytes}`));
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve()));
const port = (server.address() as net.AddressInfo).port;

const arm: Record<string, (request: http.ClientRequest) => unknown> = {
  "timeout option": () => {},
  "setTimeout()": (request) => request.setTimeout(400),
};
for (const [name, set] of Object.entries(arm)) {
  for (const listen of [false, true]) {
    for (const pause of [100, 700]) {
      const seen: string[] = [];
      const options = name === "timeout option" ? { timeout: 400 } : {};
      const request = http.request({ host: "127.0.0.1", port, method: "POST", ...options }, (response) => {
        let text = "";
        response.on("data", (chunk) => (text += chunk)).on("end", () => seen.push(`answer ${text}`));
      });
      set(request);
      if (listen) request.on("timeout", () => seen.push("timeout"));
      request.on("error", (error: any) => seen.push(`error ${error.code}`));
      const closed = new Promise<void>((resolve) => request.on("close", () => resolve()));
      for (let i = 0; i < (pause === 100 ? 7 : 2); i++) {
        request.write("x".repeat(1000));
        await wait(pause);
      }
      request.end();
      await closed;
      console.log(name, listen ? "with a listener," : "no listener,", `rests of ${pause} ms:`, seen.join(", "));
    }
  }
}

// A server that never answers: at most one error, and nothing after 'close'.
const silent = net.createServer(() => {});
await new Promise<void>((resolve) => silent.listen(0, "127.0.0.1", () => resolve()));
const logs: string[][] = [];
for (let i = 0; i < 40; i++) {
  const seen: string[] = [];
  logs.push(seen);
  const request = http.request({
    host: "127.0.0.1",
    port: (silent.address() as net.AddressInfo).port,
    method: i % 4 < 2 ? "GET" : "POST",
    timeout: 100 + (i % 5),
    agent: false,
  });
  for (const event of ["error", "close"]) request.on(event, () => seen.push(event));
  if (i % 2) request.on("timeout", () => seen.push("timeout"));
  if (i % 4 >= 2) request.write("x");
  request.end();
}
await wait(500);
const late = (seen: string[]) => seen.includes("close") && seen.at(-1) !== "close";
const many = (event: string) => logs.filter((seen) => seen.filter((e) => e === event).length > 1).length;
console.log("too many errors", many("error"), "closes", many("close"), "timeouts", many("timeout"));
console.log("events after close", logs.filter(late).length);

const request = http.request({ host: "127.0.0.1", port, method: "POST" });
request.setHeader("a", "1");
request.removeHeader("a");
request.write("body");
for (const change of [() => request.setHeader("a", "2"), () => request.removeHeader("a")]) {
  try {
    change();
    console.log("no error");
  } catch (error: any) {
    console.log(error.code, error.message);
  }
}
const answer = new Promise<any>((resolve) => request.on("response", resolve));
request.end();
(await answer).resume();

// The second request finds an open connection.
let texts: string[] = [];
const raw = net.createServer((socket) => {
  socket.on("data", (chunk) => {
    texts.push(chunk.toString());
    if (!texts.join("").endsWith("0\r\n\r\n")) return;
    console.log(texts.length, JSON.stringify(texts.join("").split("\r\n\r\n").slice(1).join("|")));
    texts = [];
    socket.write("HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
  });
});
await new Promise<void>((resolve) => raw.listen(0, "127.0.0.1", () => resolve()));
const agent = new http.Agent({ keepAlive: true, maxSockets: 1 });
for (let i = 0; i < 3; i++) {
  await new Promise<void>((resolve) => {
    const request = http.request(
      { host: "127.0.0.1", port: (raw.address() as net.AddressInfo).port, method: "POST", agent },
      (response) => {
        response.on("end", resolve);
        response.resume();
      },
    );
    request.write("small");
    request.end();
  });
  await wait(5);
}
process.exit(0);
