// `pipe()` and `pipeline()` start a source that already holds data on a later
// tick, as `resume()` and `on("data")` do: a listener added to the destination
// right after the call hears every chunk. Next.js pipes a server action's body
// into a form parser and attaches the parser's listeners after that.
import { createWriteStream, readFileSync, unlinkSync } from "node:fs";
import http from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PassThrough, Readable, Transform, Writable, pipeline } from "node:stream";
import { pipeline as pipelinePromise } from "node:stream/promises";

const source = (...parts: string[]) => {
  const stream = new Readable({ read() {} });
  for (const part of parts) stream.push(part);
  stream.push(null);
  return stream;
};
const sink = (log: string[], name = "w") =>
  new Writable({
    write(chunk, _encoding, callback) { log.push(name + chunk); callback(); },
    final(callback) { log.push(name + "-final"); callback(); },
  });
const through = (log: string[]) =>
  new Transform({ transform(chunk, _encoding, callback) { log.push("t" + chunk); callback(null, chunk); } });
const settle = () => new Promise((resolve) => setTimeout(resolve, 15));
const noError = () => {};

const starts: Record<string, (stream: Readable, log: string[]) => void> = {
  pipe: (stream, log) => { stream.pipe(sink(log)); },
  "pipe twice": (stream, log) => { stream.pipe(sink(log, "a")); stream.pipe(sink(log, "b")); },
  "pipe, end: false": (stream, log) => { stream.pipe(sink(log), { end: false }); },
  "pipe a transform": (stream, log) => { stream.pipe(through(log)).pipe(sink(log)); },
  pipeline: (stream, log) => { pipeline(stream, sink(log), (error) => log.push(`callback ${error}`)); },
  "pipeline promise": (stream, log) => { pipelinePromise(stream, through(log), sink(log)).then(() => log.push("resolved"), noError); },
  "on data": (stream, log) => { stream.on("data", (chunk) => log.push("d" + chunk)); stream.on("end", () => log.push("end")); },
  resume: (stream, log) => { stream.resume(); stream.on("data", (chunk) => log.push("d" + chunk)); stream.on("end", () => log.push("end")); },
};
const sources: Record<string, () => Readable> = {
  buffered: () => source("1", "2"),
  "end only": () => source(),
  "paused first": () => source("1", "2").pause(),
  "Readable.from": () => Readable.from(["1", "2"]),
  passthrough: () => { const stream = new PassThrough(); stream.write("1"); stream.end("2"); return stream; },
};
for (const [from, make] of Object.entries(sources)) {
  for (const [how, start] of Object.entries(starts)) {
    const log: string[] = [];
    start(make(), log);
    // Nothing is delivered inside the call, whatever is delivered later.
    const inside = log.length;
    await settle();
    console.log(`${from}, ${how}: ${inside} inside; ${log.join(" ")}`);
  }
}

// Against the other queues.
for (const [how, start] of Object.entries(starts)) {
  const log: string[] = [];
  process.nextTick(() => log.push("[tick before]"));
  start(source("1", "2"), log);
  process.nextTick(() => log.push("[tick after]"));
  setImmediate(() => log.push("[immediate]"));
  await settle();
  const at = (mark: string) => log.indexOf(mark);
  const first = log.findIndex((entry) => /^[abdtw]1/.test(entry));
  console.log(how, "first chunk after the tick before:", first > at("[tick before]"), "before the immediate:", first < at("[immediate]"));
}

// The source is unpiped or paused before the flow starts: it keeps its data.
for (const [label, act] of Object.entries({
  unpiped: (from: Readable, to: Writable) => { from.unpipe(to); },
  paused: (from: Readable) => { from.pause(); },
  "piped elsewhere": (from: Readable, to: Writable) => { from.unpipe(to); },
})) {
  const log: string[] = [];
  const from = source("1", "2");
  const to = sink(log);
  to.on("error", noError);
  from.pipe(to);
  act(from, to);
  if (label === "piped elsewhere") from.pipe(sink(log, "x"));
  await settle();
  console.log(label, log.join(" ") || "nothing", from.readableLength, from.readableFlowing);
}

// Destinations that take their time.
const slow = (log: string[]) =>
  new Writable({ highWaterMark: 1, write(chunk, _encoding, callback) { log.push(String(chunk)); setTimeout(callback, 1); } });
for (const [from, make] of Object.entries(sources)) {
  const direct: string[] = [];
  await pipelinePromise(make(), slow(direct));
  const passed: string[] = [];
  await pipelinePromise(make(), new PassThrough(), slow(passed));
  const file = join(tmpdir(), `pipe-later-tick-${process.pid}`);
  await pipelinePromise(make(), createWriteStream(file));
  console.log(from, "slow:", direct.join(" "), "/", passed.join(" "), "file:", JSON.stringify(readFileSync(file, "utf8")));
  unlinkSync(file);
}

// A parser that reports what it read, listened to only after the pipeline.
class Parser extends Writable {
  _write(chunk: any, _encoding: any, callback: any) { this.emit("field", String(chunk)); callback(); }
}
const server = http.createServer(async (request, response) => {
  const seen: string[] = [];
  const kept = new Readable({ read() {} });
  for await (const chunk of request) kept.push(chunk);
  kept.push(null);
  const parser = new Parser();
  const done = pipelinePromise(kept, new PassThrough(), parser);
  parser.on("field", (value: string) => seen.push(value));
  parser.on("finish", () => seen.push("finish"));
  await done;
  response.end(seen.join(" "));
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
const url = `http://127.0.0.1:${(server.address() as any).port}/`;
console.log("request body:", await (await fetch(url, { method: "POST", body: "hello" })).text());
server.close();
(server as any).closeAllConnections();
