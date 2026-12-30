// effect-fiber: Effect-style generator/fiber code with the effect package (effect@4.0.4, MIT): services from Layers,
// Ref state, Effect.gen + yield*, Effect.forEach with concurrency 8, pipe/map/flatMap chains. 100 K command handlers.
import { Context, Effect, Layer, Ref } from "effect";
const now = () => performance.now();
const phases: Record<string, number> = {};
function phase(name: string, t0: number): void { phases[name] = Math.round((now() - t0) * 10) / 10; }
function hashNum(n: number, h0?: number): number {
  const s = String(n);
  let h = h0 === undefined ? 0x811c9dc5 : h0;
  for (let i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 0x01000193); }
  return h >>> 0;
}
function rng(seed: number): () => number { // mulberry32: same data on every engine
  let a = seed >>> 0;
  return function () {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
function done(bench: string, check: number): void { console.log("BENCH " + JSON.stringify({ bench: bench, phases: phases, check: String(check) })); }
interface StoreShape {
  get: (id: string) => Effect.Effect<number>;
  put: (id: string, v: number) => Effect.Effect<void>;
}
interface LogShape {
  line: (s: string) => Effect.Effect<void>;
  count: () => Effect.Effect<number>;
}
const Store = Context.Service<StoreShape>("Store");
const Log = Context.Service<LogShape>("Log");

const StoreLive = Layer.effect(
  Store,
  Effect.gen(function* () {
    const ref = yield* Ref.make(new Map<string, number>());
    return {
      get: (id: string) => Effect.map(Ref.get(ref), (m) => m.get(id) ?? 0),
      put: (id: string, v: number) =>
        Ref.update(ref, (m) => {
          m.set(id, v);
          return m;
        }),
    };
  }),
);

const LogLive = Layer.effect(
  Log,
  Effect.gen(function* () {
    const ref = yield* Ref.make(0);
    return {
      line: (s: string) => Ref.update(ref, (n) => n + (s.length & 1) + 1),
      count: () => Ref.get(ref),
    };
  }),
);

interface Command {
  readonly type: string;
  readonly threadId: string;
  readonly seq: number;
}

const decode = (i: number): Effect.Effect<Command> =>
  Effect.succeed({ type: i % 3 === 0 ? "thread.turn.start" : "thread.message.append", threadId: "thread-" + (i % 64), seq: i });

const handle = (i: number) =>
  Effect.gen(function* () {
    const store = yield* Store;
    const log = yield* Log;
    const cmd = yield* decode(i);
    const prev = yield* store.get(cmd.threadId);
    const next = yield* Effect.succeed(prev + cmd.seq).pipe(
      Effect.map((n) => n * 2),
      Effect.flatMap((n) => (n % 7 === 0 ? Effect.succeed(n) : Effect.succeed(n + 1))),
      Effect.map((n) => n % 1000003),
    );
    yield* store.put(cmd.threadId, next);
    if (cmd.type === "thread.turn.start") yield* log.line(cmd.type + ":" + cmd.threadId);
    return next;
  });

const N = Number(process.argv[2]);

const program = Effect.gen(function* () {
  const xs = yield* Effect.forEach(
    Array.from({ length: N }, (_, i) => i),
    handle,
    { concurrency: 8 },
  );
  let h = 0;
  for (let i = 0; i < xs.length; i += 97) h = hashNum(xs[i], h);
  const log = yield* Log;
  const lines = yield* log.count();
  return h ^ lines;
});

const t0 = now();
Effect.runPromise(program.pipe(Effect.provide(Layer.mergeAll(StoreLive, LogLive)))).then((h) => {
  phase("run", t0);
  done("effect-fiber", h >>> 0);
});
