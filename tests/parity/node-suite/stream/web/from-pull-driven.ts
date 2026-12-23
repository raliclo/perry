// ReadableStream.from is a pull source: one next() for each read, nothing
// before the first one, a step that waits keeps the stream open, and cancel
// runs the iterator's return().
const log = (...a: unknown[]) => console.log(...a);
const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const from = (source: any): ReadableStream<any> => (ReadableStream as any).from(source);
const failure = (e: any) => [e.name, e.code, e.message];

async function drain(label: string, source: any) {
  const reader = from(source).getReader();
  const got: unknown[] = [];
  try {
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      got.push(value);
    }
    await reader.closed;
    log(label, got, "closed");
  } catch (e: any) {
    log(label, got, ...failure(e));
  }
}

async function* timers() {
  yield "a";
  await wait(3);
  yield "b";
  await wait(1);
  yield "c";
}
async function* fails(before: number) {
  for (let i = 0; i < before; i++) {
    await wait(1);
    yield i;
  }
  throw new RangeError("after " + before);
}
const iterator = (it: any) => ({ [Symbol.asyncIterator]: () => it });
const syncIterator = (it: any) => ({ [Symbol.iterator]: () => it });

await drain("timers", timers());
await drain("fails first", fails(0));
await drain("fails between", fails(2));
await drain("array of promises", [Promise.resolve(1), 2, wait(1).then(() => 3)]);
await drain("rejected value", syncIterator({ next: () => ({ done: false, value: Promise.reject(new Error("p")) }) }));
await drain("set and map", new Set([1, 2]));
await drain("string", "a€");
await drain("undefined and null", [undefined, null]);
await drain("next returns a number", iterator({ next: () => 5 }));
await drain("next throws", iterator({ next() { throw new Error("n"); } }));
let live = [1, 2];
await drain("array grows", {
  *[Symbol.iterator]() {
    for (const x of live) {
      if (x === 2) live.push(3);
      yield x;
      if (live.length > 3) return;
    }
  },
});

// Demand: an infinite source with a counter.
{
  let calls = 0;
  const stream = from(iterator({ next: () => ({ done: false, value: ++calls }) }));
  await wait(2);
  log("unread", calls);
  const reader = stream.getReader();
  await reader.read();
  await wait(2);
  log("one read", calls);
  log("parked reads", (await Promise.all([reader.read(), reader.read()])).map((r: any) => r.value), calls);
  log("cancel without return", await reader.cancel("x"), calls);
}

// cancel -> return(reason)
async function cancelled(label: string, members: any, make = iterator) {
  const reader = from(make({ next: () => ({ done: false, value: 1 }), ...members })).getReader();
  await reader.read();
  try {
    log(label, await reader.cancel("why"));
  } catch (e: any) {
    log(label, e.name, e.code, e.name === "TypeError" && !e.code ? "" : e.message);
  }
}
await cancelled("return", { return(reason: any) { log("return got", reason, arguments.length); return {}; } });
await cancelled("return waits", { async return() { await wait(1); log("returned"); return {}; } });
await cancelled("return number", { return: () => 5 });
await cancelled("return throws", { return() { throw new Error("r"); } });
await cancelled("return rejects", { return: () => Promise.reject(new Error("rr")) });
await cancelled("return null", { return: null });
await cancelled("sync return", { return(reason: any) { log("return got", reason); return { done: true }; } }, syncIterator);
await cancelled("sync without return", {}, syncIterator);

// Cancelled while a step is pending: the late step is dropped.
{
  const steps: string[] = [];
  const stream = from((async function* () {
    try {
      yield 1;
      await wait(3);
      steps.push("late");
      yield 2;
    } finally {
      steps.push("finally");
    }
  })());
  const reader = stream.getReader();
  await reader.read();
  const pending = reader.read();
  await wait(1);
  const cancelling = reader.cancel();
  log("pending read", await pending);
  await cancelling;
  log("steps", steps);
}

// Consumers.
{
  const order: string[] = [];
  const source = async function* () {
    try {
      for (let i = 0; i < 4; i++) {
        order.push("give " + i);
        yield i;
      }
    } finally {
      order.push("finally");
    }
  };
  for await (const x of from(source()) as any) {
    order.push("take " + x);
    if (x === 1) break;
  }
  log("for await", order.join());
  const kept = from(source());
  for await (const x of (kept as any).values({ preventCancel: true })) break;
  log("preventCancel", kept.locked, (await kept.getReader().read()).value);
}
{
  const [a, b] = from(timers()).tee();
  const all = async (s: any) => { const got = []; for await (const x of s) got.push(x); return got; };
  log("tee", await Promise.all([all(a), all(b)]));
}
{
  let given = 0;
  let most = 0;
  let written = 0;
  const source = (function* () { while (given < 20) yield ++given; })();
  await from(source).pipeTo(new WritableStream({
    async write() { most = Math.max(most, given - written); await wait(0); written++; },
  }));
  log("pipeTo", written, most <= 3);
  const why: string[] = [];
  await from((async function* () { try { yield 1; yield 2; } finally { why.push("finally"); } })())
    .pipeTo(new WritableStream({ write() { throw new Error("sink"); } }))
    .catch((e) => why.push(e.message));
  log("pipeTo fails", why);
}
{
  const bytes = (async function* () { yield new TextEncoder().encode("he"); await wait(1); yield new TextEncoder().encode("llo"); })();
  let text = "";
  for await (const part of from(bytes).pipeThrough(new TextDecoderStream() as any) as any) text += part;
  log("pipeThrough", text);
}

// What is refused.
for (const [label, value] of [
  ["number", 5], ["undefined", undefined], ["null", null], ["bare next", { next() {} }],
  ["iterator number", { [Symbol.asyncIterator]: () => 5 }], ["not a function", { [Symbol.asyncIterator]: 5 }],
] as [string, any][]) {
  try {
    from(value);
    log(label, "ok");
  } catch (e: any) {
    log(label, ...failure(e).slice(0, 2));
  }
}
const chunk = Promise.resolve(1);
const holder = new ReadableStream({ start(c) { c.enqueue(chunk); c.close(); } });
log("a promise is an ordinary chunk", (await holder.getReader().read()).value === chunk);
