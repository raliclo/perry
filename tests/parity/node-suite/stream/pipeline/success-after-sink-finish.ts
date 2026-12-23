// pipeline() with function and composed stages reports success only after the
// last sink's 'finish', and an error of a slow sink reaches the callback.
import { PassThrough, Readable, Transform, Writable, compose, pipeline } from "node:stream";
import { pipeline as pipelinePromise } from "node:stream/promises";

const wait = (ms: number) => new Promise<any>((r) => setTimeout(r, ms, "never settled"));
const code = (e: any) => (e ? (e.code ?? e.message) : "success");
const letters = ["a", "b", "c", "d"];

function lateSource() {
  const source = new Readable({ read() {} });
  letters.forEach((letter, i) => setTimeout(() => source.push(letter), 2 * i + 2));
  setTimeout(() => source.push(null), 12);
  return source;
}
async function* generate() { yield* letters; }
async function* slowGenerate() { for (const letter of letters) { await wait(1); yield letter; } }
async function* mark(source: any) { for await (const chunk of source) yield String(chunk) + "!"; }
const upper = () => new Transform({ transform(c, _e, cb) { cb(null, String(c).toUpperCase()); } });
const slowUpper = () => new Transform({ transform(c, _e, cb) { setTimeout(() => cb(null, String(c).toUpperCase()), 1); } });

const pipelines: Record<string, () => any[]> = {
  "generator": () => [generate],
  "generator object": () => [slowGenerate()],
  "array, function": () => [letters, mark],
  "late source, function": () => [lateSource(), mark],
  "late source, function, PassThrough": () => [lateSource(), mark, new PassThrough()],
  "generator, PassThrough": () => [generate, new PassThrough()],
  "slow generator, function, Transform, function": () => [slowGenerate, mark, upper(), mark],
  "array, compose(PassThrough, PassThrough)": () => [Readable.from(letters), compose(new PassThrough(), new PassThrough())],
  "late source, compose(PassThrough, PassThrough)": () => [lateSource(), compose(new PassThrough(), new PassThrough())],
  "late source, compose(slow Transform, function)": () => [lateSource(), compose(slowUpper(), mark as any)],
  "generator, compose(function)": () => [generate, compose(mark as any)],
};

async function main() {
  for (const [name, stages] of Object.entries(pipelines)) {
    for (const failAt of [0, 1, 3]) {
      for (const form of ["callback", "promise"]) {
        const seen: string[] = [];
        let writes = 0;
        let finished = false;
        const sink = new Writable({
          highWaterMark: 1,
          write(chunk, _e, cb) {
            const fails = ++writes === failAt;
            setTimeout(() => { if (!fails) seen.push(String(chunk)); cb(fails ? new Error("sink") : null); }, 2);
          },
          final(cb) { setTimeout(cb, 2); },
        });
        sink.on("finish", () => { finished = true; });
        const all = [...stages(), sink] as any[];
        const settled = form === "callback"
          ? new Promise((done) => (pipeline as any)(...all, (e: any) => done(code(e))))
          : (pipelinePromise as any)(...all).then(() => "success", code);
        const result = await Promise.race([settled, wait(400)]);
        const received = failAt === 0 ? seen.join(" ") : `${seen.length} written`;
        console.log(`${name}, ${failAt ? "write " + failAt + " fails" : "slow sink"}, ${form}: ${result}, ${received}, finished ${finished}`);
      }
    }
  }
}
main();
