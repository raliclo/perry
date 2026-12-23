// A request body that is a stream is sent while it is read: chunked, late
// chunks included. When the stream fails, so does the request, and the server
// sees an incomplete one.
import http from "node:http";
import net from "node:net";

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
let log: string[] = [];
const server = http.createServer((request, response) => {
  const path = request.url!;
  const { "content-length": length, "transfer-encoding": encoding } = request.headers;
  let size = 0;
  log.push(`${request.method} ${path} length=${length} encoding=${encoding}`);
  request.on("error", (error: any) => log.push(`error ${error.code}`));
  request.on("data", (chunk) => (size += chunk.length));
  request.on("close", () => log.push(`complete=${request.complete} size=${size}`));
  if (path === "/early") return void response.end("early");
  if (path === "/destroy") return void request.once("data", () => request.socket.destroy());
  request.on("end", () => {
    const redirect = Number(path.slice(1));
    if (redirect) response.writeHead(redirect, { location: "/to" });
    response.end(`got ${size}`);
  });
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve()));
const base = `http://127.0.0.1:${(server.address() as net.AddressInfo).port}`;

function source(chunks: any[], delay: number, failure?: Error) {
  let next = 0;
  return new ReadableStream({
    async pull(controller) {
      if (delay) await wait(delay);
      if (next < chunks.length) controller.enqueue(chunks[next++]);
      else if (failure) controller.error(failure);
      else controller.close();
    },
    cancel(reason) {
      log.push(`cancel ${reason?.message}`);
    },
  });
}

async function show(label: string, send: () => Promise<Response>) {
  log = [];
  let result: string;
  try {
    const response = await send();
    result = `${response.status} ${await response.text()}`;
  } catch (error: any) {
    const cause = error.cause;
    result = `${error.name}: ${error.message}`;
    if (cause instanceof RangeError) result += ` / ${cause.message}`;
    else if (cause instanceof TypeError) result += " / TypeError";
  }
  await wait(60);
  console.log(`${label}: ${result}`);
  for (const line of log) console.log("  ", line);
}
const post = (path: string, body: any, more: any = {}) =>
  fetch(base + path, { method: "POST", body, duplex: "half", ...more } as any);
const bytes = new Uint8Array([1, 2, 3]);

await show("at once", () => post("/", source([bytes, bytes], 0)));
await show("late", () => post("/", source([bytes, bytes], 10)));
await show("empty", () => post("/", source([], 0)));
await show("strings", () => post("/", source(["ab", "c"], 0)));
await show("known length", () => post("/", source([bytes], 0), { headers: { "content-length": "3" } }));
await show("a number", () => post("/", source([5], 0)));
await show("fails first", () => post("/", source([], 0, new RangeError("mine"))));
await show("fails later", () => post("/", source([bytes], 10, new RangeError("mine"))));
await show("a Request", () => fetch(new Request(base + "/", { method: "POST", body: source([bytes, bytes], 10), duplex: "half" } as any)));
await show("a failing Request", () => fetch(new Request(base + "/", { method: "POST", body: source([bytes], 10, new RangeError("mine")), duplex: "half" } as any)));
await show("a generator", () => post("/", (async function* () { yield bytes; await wait(5); yield bytes; })()));
for (const status of [303, 307]) await show(`redirect ${status}`, () => post(`/${status}`, source([bytes], 0)));
await show("answered early", () => post("/early", source([bytes, bytes, bytes, bytes], 20)));
await show("destroyed", () => post("/destroy", source([bytes, bytes, bytes], 20)));
await show("aborted", () => {
  const controller = new AbortController();
  setTimeout(() => controller.abort(new RangeError("stop")), 30);
  const body = new ReadableStream({ start: (stream) => stream.enqueue(bytes) });
  return post("/", body, { signal: controller.signal });
});
await show("aborted before", () => post("/", source([bytes], 0), { signal: AbortSignal.abort(new RangeError("stop")) }));
await show("next", () => fetch(base + "/"));

// A server that reads nothing stops the stream.
let socket: net.Socket;
const silent = net.createServer((accepted) => {
  socket = accepted.pause();
  socket.on("error", () => {});
});
await new Promise<void>((resolve) => silent.listen(0, "127.0.0.1", () => resolve()));
let pulls = 0;
const big = new Uint8Array(65536);
const pending = fetch(`http://127.0.0.1:${(silent.address() as net.AddressInfo).port}/`, {
  method: "POST",
  duplex: "half",
  body: new ReadableStream({
    pull(controller) {
      pulls++;
      controller.enqueue(big);
    },
  }),
} as any).catch((error) => error.message);
await wait(400);
const before = pulls;
await wait(300);
console.log("stops:", pulls === before, pulls > 1, pulls < 500);
socket!.destroy();
console.log(await pending);
process.exit(0);
