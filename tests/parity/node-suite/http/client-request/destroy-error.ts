// #17838: the error given to destroy() is the one the request emits.
import http from "node:http";

const server = http.createServer((request, response) => {
  if (request.url === "/part") response.write("x");
  if (request.url === "/ok") response.end("ok");
});
server.on("clientError", () => {});
await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
const { port } = server.address() as any;

const keepAlive = new http.Agent({ keepAlive: true });
const mine = () => new Error("mine");
const options = (path: string, more = {}) => ({ host: "127.0.0.1", port, path, ...more });

type Log = (entry: string) => void;
const show = (label: string, make: (log: Log) => http.ClientRequest) =>
  new Promise<void>((done) => {
    const log: string[] = [];
    const request = make((entry) => log.push(entry));
    request.on("error", (error: any) => {
      log.push("error " + (error instanceof Error ? error.message : JSON.stringify(error)) + " " + error?.code);
    });
    request.on("close", () => {
      log.push("close " + request.destroyed);
      setTimeout(() => {
        console.log(label + ":", log.join(", "));
        done();
      }, 30);
    });
  });

await show("timeout option", (log) => {
  const request = http.get(options("/hang", { timeout: 30 }));
  return request.on("timeout", () => {
    log("timeout");
    request.destroy(mine());
  });
});
await show("setTimeout", () => {
  const request = http.get(options("/hang"));
  return request.setTimeout(30, () => request.destroy(mine()));
});
await show("no error", () => {
  const request = http.get(options("/hang", { timeout: 30 }));
  return request.on("timeout", () => request.destroy());
});
await show("twice", () => {
  const request = http.get(options("/hang", { timeout: 30 }));
  return request.on("timeout", () => {
    request.destroy(new Error("first"));
    request.destroy(new Error("second"));
  });
});
await show("dynamic name", () => {
  const request: any = http.get(options("/hang"));
  const name = ["des", "troy"].join("");
  setTimeout(() => console.log("returns the request", request[name](mine()) === request), 20);
  return request;
});

for (const agent of [undefined, keepAlive, false] as any[]) {
  const kind = agent === keepAlive ? "keepAlive" : agent === false ? "no agent" : "default";
  await show(kind + ", at once", () => http.get(options("/hang", { agent })).destroy(mine()));
  await show(kind + ", in socket", () => {
    const request = http.get(options("/hang", { agent }));
    return request.on("socket", () => request.destroy(mine()));
  });
  await show(kind + ", never ended", () => {
    const request = http.request(options("/hang", { agent }));
    setTimeout(() => request.destroy(mine()), 20);
    return request;
  });
  await show(kind + ", while the response streams", (log) => {
    const request = http.get(options("/part", { agent }), (response) => {
      response.on("error", (error) => log("response error " + error.message));
      response.on("aborted", () => log("aborted"));
      response.on("close", () => log("response close"));
      response.on("data", () => request.destroy(mine()));
    });
    return request;
  });
  await show(kind + ", after the close", () => {
    const request = http.get(options("/ok", { agent }), (response) => response.resume());
    return request.on("close", () => request.destroy(mine()));
  });
}

for (const value of ["text", 5, 0, "", null, false, { a: 1 }] as any[]) {
  await show(JSON.stringify(value), () => {
    const request = http.get(options("/hang"));
    setTimeout(() => request.destroy(value), 20);
    return request;
  });
}
process.exit(0);
