import http from "node:http";
import net from "node:net";

// A request's timeout is only an event: the request goes on until the server
// answers or the program destroys it.

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const head = "HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\n";

const server = net.createServer((socket) => {
  socket.on("error", () => {});
  socket.on("data", (request) => {
    const path = String(request).split(" ")[1];
    if (path === "/late") setTimeout(() => socket.write(head + "late"), 400);
    if (path === "/stall") {
      socket.write(head + "st");
      setTimeout(() => socket.write("op"), 400);
    }
    // Longer than the timeout in all, but never idle for that long.
    if (path === "/drip") {
      socket.write(head);
      let sent = 0;
      const timer = setInterval(() => {
        socket.write("x");
        if (++sent === 4) clearInterval(timer);
      }, 100);
    }
  });
});

process.on("uncaughtException", (error: any) => console.log("  uncaught", error.code, error.message));
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
const port = (server.address() as net.AddressInfo).port;

async function run(name: string, options: http.RequestOptions, prepare: (request: http.ClientRequest, seen: string[]) => void) {
  const seen: string[] = [];
  const request = http.request({ host: "127.0.0.1", port, agent: false, ...options });
  request.on("error", (error: any) => seen.push(`error ${error.code}`));
  request.on("response", (response) => {
    let body = "";
    seen.push("response");
    response.on("data", (chunk) => (body += chunk));
    response.on("end", () => seen.push(`end ${body}`));
  });
  prepare(request, seen);
  const closed = new Promise<void>((resolve) => request.on("close", () => { seen.push("close"); resolve(); }));
  request.end();
  await closed;
  console.log(name, seen.join(", "));
}

const listen = (request: http.ClientRequest, seen: string[]) => {
  request.on("timeout", () => seen.push(`timeout ${request.destroyed}`));
};

const keepAlive = new http.Agent({ keepAlive: true, maxSockets: 1 });
for (const [kind, agent] of [["no agent", false], ["agent", keepAlive]] as [string, false | http.Agent][]) {
  await run(`${kind}: late, option`, { path: "/late", timeout: 200, agent }, listen);
  await run(`${kind}: late, nobody listens`, { path: "/late", timeout: 200, agent }, () => {});
  await run(`${kind}: late, setTimeout`, { path: "/late", agent }, (request, seen) => {
    request.setTimeout(200, () => seen.push("callback"));
  });
  await run(`${kind}: stalled body`, { path: "/stall", timeout: 200, agent }, listen);
  await run(`${kind}: active body`, { path: "/drip", timeout: 250, agent }, listen);
  await run(`${kind}: no timeout after others`, { path: "/late", agent }, listen);
}
await run("cleared", { path: "/late", timeout: 200 }, (request, seen) => {
  listen(request, seen);
  request.setTimeout(0);
});
await run("cleared under way", { path: "/late", timeout: 300 }, (request, seen) => {
  listen(request, seen);
  setTimeout(() => request.setTimeout(0), 100);
});
await run("set with the response", { path: "/stall" }, (request, seen) => {
  listen(request, seen);
  request.on("response", () => request.setTimeout(200));
});
await run("destroyed by the listener", { path: "/never", timeout: 200 }, (request, seen) => {
  listen(request, seen);
  request.on("timeout", () => request.destroy());
});
await run("raised", { path: "/late" }, (request, seen) => {
  listen(request, seen);
  request.setTimeout(100);
  request.setTimeout(3000);
});

// The second request waits for the socket of the first one.
async function queued(name: string, options: http.RequestOptions, first: (request: http.ClientRequest) => void, second: (request: http.ClientRequest) => void) {
  const agent = new http.Agent({ keepAlive: true, maxSockets: 1 });
  let timeouts = 0;
  await Promise.all([
    run(`${name}, first`, { path: "/drip", agent, ...options }, (request, seen) => {
      listen(request, seen);
      request.on("socket", (socket) => socket.on("timeout", () => timeouts++));
      first(request);
    }),
    run(`${name}, second`, { path: "/late", agent }, (request, seen) => {
      listen(request, seen);
      second(request);
    }),
  ]);
  console.log(name, "socket timeouts", timeouts);
  agent.destroy();
}
await queued("queued after an option", { timeout: 250 }, () => {}, () => {});
await queued("queued after setTimeout", {}, (request) => request.setTimeout(250), () => {});
await queued("queued after the socket's own", {}, (request) => request.on("socket", (socket) => socket.setTimeout(250)), () => {});
await queued("queued and raised", {}, () => {}, (request) => { request.setTimeout(100); request.setTimeout(3000); });
await run("timeout of the socket", { path: "/late" }, (request, seen) => {
  listen(request, seen);
  request.on("socket", (socket) => socket.setTimeout(200, () => seen.push("socket timeout")));
});

// An idle socket does not keep the timeout of its last request.
await wait(400);
console.log("idle sockets", Object.values(keepAlive.freeSockets).flat().length);
keepAlive.destroy();
server.close();
