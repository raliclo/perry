// A program can give a stream the `_readableState` of another one: every read
// then answers from that state. Next.js puts the buffered copy of a request's
// body back onto the request like this after its middleware has read it.
import http from "node:http";
import net from "node:net";
import { PassThrough, Readable } from "node:stream";

const replace = (base: any, stream: any) => {
  for (const key in stream) {
    let value = stream[key];
    if (typeof value === "function") value = value.bind(base);
    base[key] = value;
  }
  return base;
};
// Next's getCloneableBody.
const cloneable = (request: any) => {
  let buffered: any = null;
  const ended = new Promise((resolve) => request.on("end", resolve));
  return {
    async finalize() {
      if (!buffered) return;
      await ended;
      replace(request, buffered);
      buffered = request;
    },
    clone() {
      const input = buffered ?? request;
      const first = new PassThrough();
      const second = new Readable({ read() {} });
      input.on("data", (chunk: any) => { first.push(chunk); second.push(chunk); });
      input.on("end", () => { first.push(null); second.push(null); });
      buffered = second;
      return first;
    },
  };
};
const source = (...parts: any[]) => {
  const stream = new Readable({ read() {} });
  for (const part of parts) stream.push(part);
  stream.push(null);
  return stream;
};
const events = (stream: any) => new Promise<string>((resolve, reject) => {
  let text = "";
  stream.on("data", (chunk: any) => { text += chunk; });
  stream.on("end", () => resolve(text));
  stream.on("error", reject);
});
const iterate = async (stream: any) => {
  let text = "";
  for await (const chunk of stream) text += chunk;
  return text;
};
const read = async (stream: any) => {
  let text = "";
  for (let chunk; (chunk = stream.read()) !== null; ) text += chunk;
  return text;
};
const piped = (stream: any) => iterate(stream.pipe(new PassThrough()));
const used = async () => {
  const stream = source("old");
  await events(stream);
  return stream;
};
const show = async (label: string, run: () => any) => {
  let timer: any;
  const result = Promise.resolve().then(run).then((v) => JSON.stringify(v), (e) => `${e.name} ${e.message}`);
  const hang = new Promise<string>((resolve) => { timer = setTimeout(resolve, 2000, "HANGS"); });
  console.log(label, await Promise.race([result, hang]));
  clearTimeout(timer);
};

for (const [name, how] of Object.entries({ events, iterate, read, piped })) {
  await show(`${name}: fresh stream`, () => how(replace(new Readable({ read() {} }), source("new", "er"))));
  await show(`${name}: used stream`, async () => how(replace(await used(), source("new", "er"))));
  await show(`${name}: state alone`, async () => {
    const stream: any = await used();
    stream._readableState = (source("new", "er") as any)._readableState;
    return how(stream);
  });
}
await show("flags", async () => {
  const before: any = await used();
  const old = [before.readableEnded, before.readable, before.destroyed];
  const stream: any = replace(before, source("new"));
  const now = [stream.readableEnded, stream.readable, stream.destroyed, stream.readableLength, stream.readableFlowing];
  await events(stream);
  return [old, now, [stream.readableEnded, stream.readableLength]];
});
await show("encoding", async () => {
  const stream: any = new Readable({ read() {} });
  stream.setEncoding("hex");
  stream.push(Buffer.from([1, 254]));
  stream.push(null);
  return iterate(replace(await used(), stream));
});
await show("first owner goes on", async () => {
  const first = new Readable({ read() {} });
  const other: any = replace(await used(), first);
  const flowing = other.readableFlowing;
  setTimeout(() => { first.push("x"); first.push(null); }, 2);
  return [flowing, await iterate(first)];
});

const ways: Record<string, (request: any) => any> = {
  "one pass": async (request) => {
    const body = cloneable(request);
    const seen = await iterate(body.clone());
    await body.finalize();
    return [seen.length, (await iterate(request)).length];
  },
  "two passes": async (request) => {
    const body = cloneable(request);
    const first = iterate(body.clone());
    const second = iterate(body.clone());
    await body.finalize();
    return [(await first).length, (await second).length, (await events(request)).length];
  },
  "finalized twice": async (request) => {
    const body = cloneable(request);
    body.clone().resume();
    await body.finalize();
    return (await piped(request)).length;
  },
  events: async (request) => {
    const body = cloneable(request);
    body.clone().resume();
    await body.finalize();
    return (await events(request)).slice(0, 5);
  },
};
const server = http.createServer(async (request, response) => {
  try {
    response.end(JSON.stringify(await ways[decodeURI(request.url!.slice(1))](request)));
  } catch (error: any) {
    response.end(`${error.name} ${error.message}`);
  }
});
const post = (path: string, body: string, late: boolean) => new Promise<string>((resolve) => {
  const socket = net.connect((server.address() as any).port, "127.0.0.1");
  let text = "";
  socket.on("data", (chunk) => { text += chunk; });
  socket.on("close", () => resolve(text.split("\r\n\r\n")[1]));
  const head = `POST /${encodeURI(path)} HTTP/1.1\r\nHost: x\r\nConnection: close\r\nContent-Length: ${body.length}\r\n\r\n`;
  if (late) {
    socket.write(head);
    setTimeout(() => socket.write(body), 20);
  } else socket.write(head + body);
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
for (const path of Object.keys(ways)) {
  for (const late of [false, true]) {
    await show(`${path}, small${late ? ", late" : ""}`, () => post(path, "hello", late));
    await show(`${path}, large${late ? ", late" : ""}`, () => post(path, "0123456789".repeat(25000), late));
  }
}
server.close();
