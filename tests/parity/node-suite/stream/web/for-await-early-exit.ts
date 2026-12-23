// Leaving a `for await` loop over a web stream cancels the stream and waits for
// it; every way out of the loop releases the lock.
import "node:stream/web";

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
let log: string[] = [];

const plain = () =>
  new ReadableStream({
    pull: (controller) => controller.enqueue(1),
    async cancel(reason) {
      log.push(`cancel ${reason}`);
      await wait(2);
      log.push("cancelled");
    },
  });
const from = () =>
  (ReadableStream as any).from(
    (async function* () {
      try {
        yield 1;
        yield 2;
      } finally {
        await wait(2);
        log.push("finally");
      }
    })(),
  ) as ReadableStream;

const breakParameter = async (stream: ReadableStream) => {
  for await (const _ of stream as any) break;
};
const exits: Record<string, (make: () => ReadableStream) => any> = {
  "break, local": async (make) => {
    const stream = make();
    for await (const _ of stream as any) break;
    return stream;
  },
  "break, new local": async () => {
    const stream = new ReadableStream({
      start: (controller) => controller.enqueue(1),
      cancel: () => void log.push("cancel"),
    });
    for await (const _ of stream as any) break;
    return stream;
  },
  "break, any": async (make) => {
    const stream: any = make();
    for await (const _ of stream) break;
    return stream;
  },
  "break, parameter": async (make) => {
    const stream = make();
    await breakParameter(stream);
    return stream;
  },
  "break, values()": async (make) => {
    const stream = make();
    for await (const _ of (stream as any).values()) break;
    return stream;
  },
  "break, preventCancel": async (make) => {
    const stream = make();
    for await (const _ of (stream as any).values({ preventCancel: true })) break;
    return stream;
  },
  return: async (make) => {
    const stream = make();
    await (async () => {
      for await (const _ of stream as any) return;
    })();
    return stream;
  },
  throw: async (make) => {
    const stream = make();
    try {
      for await (const _ of stream as any) throw new Error("from the body");
    } catch (error: any) {
      log.push(error.message);
    }
    return stream;
  },
  "continue outer": async (make) => {
    const stream = make();
    outer: for (const _ of [1]) {
      for await (const _ of stream as any) continue outer;
    }
    return stream;
  },
  "break outer": async (make) => {
    const stream = make();
    outer: for (const _ of [1]) {
      for await (const _ of stream as any) break outer;
    }
    return stream;
  },
  "a failing assignment": async (make) => {
    const stream = make();
    try {
      for await (const { a: { b } } of stream as any) log.push(String(b));
    } catch (error: any) {
      log.push(error.constructor.name);
    }
    return stream;
  },
};
for (const [name, exit] of Object.entries(exits)) {
  for (const make of [plain, from]) {
    log = [];
    const stream = await exit(make);
    console.log(make === plain ? "plain" : "from", name, log.join(", "), "locked", stream.locked);
  }
}

// At module level.
log = [];
const top = plain();
for await (const _ of top as any) break;
console.log("module level", log.join(", "), top.locked);

// A failing cancel() fails a break, not a throw.
for (const how of ["break", "throw"]) {
  const stream = new ReadableStream({
    start: (controller) => controller.enqueue(1),
    cancel: () => Promise.reject(new Error("cancel failed")),
  });
  try {
    for await (const _ of stream as any) {
      if (how === "break") break;
      throw new Error("from the body");
    }
  } catch (error: any) {
    console.log("a failing cancel(),", how, error.message);
  }
}

// To the end and to an error: nothing is cancelled, and the lock is released.
for (const chunks of [0, 2]) {
  for (const late of [false, true]) {
    for (const end of ["close", "error"]) {
      log = [];
      let n = 0;
      const stream = new ReadableStream({
        async pull(controller) {
          if (late) await wait(1);
          if (n++ < chunks) controller.enqueue(n);
          else if (end === "close") controller.close();
          else controller.error(new Error("source"));
        },
        cancel: () => void log.push("cancel"),
      });
      try {
        for await (const chunk of stream as any) {
          if (chunk === 1) continue;
          log.push(String(chunk));
        }
        log.push("end", String(stream.locked));
      } catch (error: any) {
        log.push(error.message, String(stream.locked));
      }
      console.log(chunks, late ? "late" : "at once", end, log.join(", "));
    }
  }
}

// next() and return() by hand.
{
  const stream = new ReadableStream({
    start(controller) {
      controller.enqueue("a");
      controller.close();
    },
  });
  const iterator = (stream as any).values();
  console.log(await iterator.next(), stream.locked);
  console.log(await iterator.next(), stream.locked);
  console.log(await iterator.next(), await iterator.return("r"), stream.locked);
}

// The body of a response.
{
  const response = new Response(plain().pipeThrough(new TransformStream({
    transform: (_, controller) => controller.enqueue(new Uint8Array([1])),
  })));
  log = [];
  for await (const chunk of response.body as any) {
    log.push(String(chunk.length));
    break;
  }
  console.log("response body", log[0], response.body!.locked);
}
process.exit(0);
