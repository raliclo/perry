// A server in another process closes each connection right after its answer
// and does not say so: no request is lost. After a longer delay a request can
// meet the close, in Node too, but the server never sees it twice. A HEAD
// tells the server to close, and its connection takes no other request.
import { spawn } from "node:child_process";
import net from "node:net";

if (process.env.PERRY_CLOSING_SERVER) {
  let requests = 0;
  let heads = new Set<string>();
  const server = net.createServer({ allowHalfOpen: true }, (socket) => {
    let ended = false;
    socket.on("error", () => {});
    socket.on("end", () => socket.end());
    socket.on("data", (data) => {
      const text = data.toString("latin1");
      const [method, path] = text.split(" ");
      if (path === "/stats") {
        const stats = `${requests} ${[...heads].join()}`;
        requests = 0;
        heads = new Set();
        socket.end(`HTTP/1.1 200 OK\r\nContent-Length: ${stats.length}\r\nConnection: close\r\n\r\n${stats}`);
        return;
      }
      if (ended) return void socket.destroy();
      requests++;
      if (method === "HEAD") heads.add(/^connection: *(.*)\r$/im.exec(text)?.[1] ?? "none");
      socket.write(`HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n${method === "HEAD" ? "" : "ok"}`);
      const close = () => {
        ended = true;
        socket.end();
      };
      if (path === "/tick") close();
      else if (path === "/immediate") setImmediate(close);
      else if (path === "/1ms") setTimeout(close, 1);
    });
  });
  server.listen(0, "127.0.0.1", () => console.log((server.address() as net.AddressInfo).port));
  await new Promise(() => {});
}

const child = spawn(process.execPath, [...process.execArgv, ...process.argv.slice(1)], {
  env: { ...process.env, PERRY_CLOSING_SERVER: "1" },
  stdio: ["ignore", "pipe", "inherit"],
});
const port = await new Promise<string>((resolve) => {
  child.stdout.once("data", (data) => resolve(data.toString().trim()));
});
const base = `http://127.0.0.1:${port}`;
const count = 500;
for (const path of ["/tick", "/immediate", "/1ms", "/open"]) {
  for (const method of ["GET", "HEAD", "POST"]) {
    let answered = 0;
    let failed = 0;
    for (let i = 0; i < count; i++) {
      try {
        const response = await fetch(base + path, { method, body: method === "POST" ? "x" : undefined });
        await response.text();
        answered++;
      } catch {
        failed++;
      }
    }
    await new Promise((resolve) => setTimeout(resolve, 30));
    const [requests, connection] = (await (await fetch(base + "/stats")).text()).split(" ");
    const lost = path === "/1ms" && method !== "HEAD" ? "" : ` lost ${failed}`;
    console.log(path, method, answered + failed === count, Number(requests) === answered, connection, lost);
  }
}
child.kill();
process.exit(0);
