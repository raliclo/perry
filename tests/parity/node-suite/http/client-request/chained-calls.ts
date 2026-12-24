// Every method of a client response and of a client request that returns `this`
// can be chained, on a typed receiver and on an untyped one.
import http from "node:http";

const server = http.createServer((request, response) => {
  const same = [
    request.pause() === request,
    request.setEncoding("utf8") === request,
    request.setTimeout(0) === request,
    request.resume() === request,
  ];
  request.resume().on("end", () => response.end(`body ${same.join()}`));
});
await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
const { port } = server.address() as any;
const options = { host: "127.0.0.1", port, method: "POST", agent: false };
const nothing = () => {};

// The chains of the reported shape, each on a response of its own.
await new Promise<void>((done) => {
  http.get({ ...options, method: "GET" }, (response) => {
    response.resume().on("end", done);
  });
});
console.log("resume().on()");
await new Promise<void>((done) => {
  http.get({ ...options, method: "GET" }, (response) => {
    let body = "";
    response
      .setEncoding("utf8")
      .on("data", (chunk) => (body += chunk))
      .on("end", () => {
        console.log("setEncoding().on()", body);
        done();
      });
  });
});
await new Promise<void>((done) => {
  http.get({ ...options, method: "GET" }, (response) => {
    response
      .pause()
      .once("end", () => {
        console.log("pause().once()");
        done();
      })
      .resume();
  });
});

// A typed receiver, one method at a time.
await new Promise<void>((done) => {
  const request = http.request(options, (response) => {
    console.log("typed response", {
      on: response.on("custom", nothing) === response,
      addListener: response.addListener("custom", nothing) === response,
      once: response.once("custom", nothing) === response,
      prependListener: response.prependListener("custom", nothing) === response,
      prependOnceListener: response.prependOnceListener("custom", nothing) === response,
      off: response.off("custom", nothing) === response,
      removeListener: response.removeListener("custom", nothing) === response,
      removeAllListeners: response.removeAllListeners("custom") === response,
      setMaxListeners: response.setMaxListeners(20) === response,
      pause: response.pause() === response,
      setEncoding: response.setEncoding("utf8") === response,
      setTimeout: response.setTimeout(0) === response,
      resume: response.resume() === response,
    });
    response.setTimeout(0).on("custom", nothing);
    response
      .on("custom", nothing)
      .addListener("custom", nothing)
      .once("custom", nothing)
      .prependListener("custom", nothing)
      .prependOnceListener("custom", nothing)
      .off("custom", nothing)
      .removeListener("custom", nothing)
      .removeAllListeners("custom")
      .setMaxListeners(20)
      .pause()
      .setEncoding("utf8")
      .resume()
      .on("end", () => {
        console.log("destroy", response.destroy() === response);
        done();
      });
  });
  console.log("typed request", {
    on: request.on("custom", nothing) === request,
    addListener: request.addListener("custom", nothing) === request,
    once: request.once("custom", nothing) === request,
    prependListener: request.prependListener("custom", nothing) === request,
    prependOnceListener: request.prependOnceListener("custom", nothing) === request,
    off: request.off("custom", nothing) === request,
    removeListener: request.removeListener("custom", nothing) === request,
    removeAllListeners: request.removeAllListeners("custom") === request,
    setHeader: request.setHeader("x-one", "1") === request,
    setTimeout: request.setTimeout(0) === request,
  });
  request
    .on("custom", nothing)
    .addListener("custom", nothing)
    .once("custom", nothing)
    .prependListener("custom", nothing)
    .prependOnceListener("custom", nothing)
    .off("custom", nothing)
    .removeListener("custom", nothing)
    .removeAllListeners("custom")
    .setHeader("x-two", "2")
    .setTimeout(0)
    .end("x")
    .on("close", nothing);
});

// The same through receivers whose type is unknown.
const responseCalls: [string, ...any[]][] = [
  ["on", "custom", nothing],
  ["addListener", "custom", nothing],
  ["once", "custom", nothing],
  ["prependListener", "custom", nothing],
  ["prependOnceListener", "custom", nothing],
  ["off", "custom", nothing],
  ["removeListener", "custom", nothing],
  ["removeAllListeners", "custom"],
  ["setMaxListeners", 20],
  ["pause"],
  ["setEncoding", "utf8"],
  ["resume"],
];
const requestCalls: [string, ...any[]][] = [
  ...responseCalls.slice(0, 8),
  ["setHeader", "x-three", "3"],
  ["setTimeout", 0],
  ["end", "x"],
];
function chain(name: string, receiver: any, calls: [string, ...any[]][]): any {
  let last = receiver;
  const other: string[] = [];
  for (const [method, ...args] of calls) {
    last = last[method](...args);
    if (last !== receiver) other.push(method);
  }
  console.log(name, calls.length, other);
  return last;
}
await new Promise<void>((done) => {
  const request: any = http.request(options);
  request.on("response", (response: any) => {
    response.pause().setEncoding("utf8").resume().on("custom", nothing);
    chain("untyped response", response, responseCalls).on("end", () => {
      console.log("destroy", response.destroy() === response);
      done();
    });
  });
  chain("untyped request", request, requestCalls).on("close", nothing);
});

// `destroy()` of a request that never went out.
const unsent = http.request(options);
unsent.on("error", nothing);
console.log("request destroy", unsent.destroy() === unsent);
await new Promise<void>((done) => unsent.on("close", done));
server.close();
