// resume() starts the flow on the next tick, so a listener added right after it
// sees the chunks that were already there. An iteration that starts after the
// stream was destroyed rejects.
import { PassThrough, Readable } from "node:stream";

const turn = () => new Promise<void>((resolve) => setImmediate(resolve));
const sources: Record<string, () => Readable> = {
  PassThrough: () => {
    const source = new PassThrough();
    source.write("hel");
    source.end("lo");
    return source;
  },
  "Readable.from": () => Readable.from(["hel", "lo"]),
  Readable: () => {
    const source = new Readable({ read() {} });
    for (const chunk of ["hel", "lo", null]) source.push(chunk);
    return source;
  },
};
const starts: Record<string, (source: Readable) => unknown> = {
  "resume()": (source) => source.resume(),
  "pause(), resume()": (source) => source.pause().resume(),
  "resume(), pause(), resume()": (source) => source.resume().pause().resume(),
};
for (const [name, make] of Object.entries(sources)) {
  for (const [how, start] of Object.entries(starts)) {
    const source = make();
    const events: string[] = [];
    source.on("end", () => events.push("end"));
    start(source);
    source.on("data", (chunk) => events.push(String(chunk)));
    await turn();
    await turn();
    console.log(name, how, events.join());
  }
}
const paused = sources.PassThrough().pause();
await turn();
paused.resume();
let text = "";
paused.on("data", (chunk) => (text += chunk));
await turn();
console.log("later", text);
const unread = sources.PassThrough();
unread.resume();
await turn();
await turn();
console.log("nobody listens", unread.readableEnded);

const attempt = async (label: string, source: Readable) => {
  source.on("error", () => {});
  await turn();
  let n = 0;
  try {
    for await (const chunk of source) n += String(chunk).length;
    console.log(label, n);
  } catch (error: any) {
    console.log(label, n, "rejected", error.code, error.message);
  }
};
await attempt("destroyed", sources.PassThrough().destroy());
await attempt("destroyed with an error", sources.PassThrough().destroy(new Error("boom")));
await attempt("ended", sources.PassThrough());
process.exit(0);
