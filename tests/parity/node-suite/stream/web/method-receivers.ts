// A stream calls the methods of its source, sink or transformer on that
// object, and the strategy's size() on nothing.
import "node:stream/web";

const is = (name: string, expected: unknown, self: unknown) =>
  console.log(name, expected === self ? "this is the object" : String(self));

const source: any = {
  start() {
    is("source start", source, this);
  },
  pull(controller: any) {
    is("source pull", source, this);
    controller.enqueue(1);
  },
  cancel() {
    is("source cancel", source, this);
  },
};
for (const type of [undefined, "bytes"]) {
  if (type) {
    source.type = type;
    source.pull = function (controller: any) {
      is("byte source pull", source, this);
      controller.enqueue(new Uint8Array(1));
    };
  }
  const reader = new ReadableStream(source).getReader();
  await reader.read();
  await reader.cancel();
}

const sink: any = {
  start() {
    is("sink start", sink, this);
  },
  write() {
    is("sink write", sink, this);
  },
  close() {
    is("sink close", sink, this);
  },
  abort() {
    is("sink abort", sink, this);
  },
};
const writer = new WritableStream(sink).getWriter();
await Promise.all([writer.write(1), writer.write(2)]);
await writer.close();
await new WritableStream(sink).abort();

const transformer: any = {
  start() {
    is("transformer start", transformer, this);
  },
  transform(chunk: any, controller: any) {
    is("transformer transform", transformer, this);
    controller.enqueue(chunk);
  },
  flush() {
    is("transformer flush", transformer, this);
  },
};
const transform = new TransformStream(transformer);
const transformWriter = transform.writable.getWriter();
transformWriter.write(1);
transformWriter.close();
for await (const _ of transform.readable as any);

const strategy: any = {
  highWaterMark: 1,
  size() {
    is("strategy size", strategy, this);
    return 1;
  },
};
new ReadableStream({ start: (controller) => controller.enqueue(1) }, strategy);
new WritableStream({}, strategy).getWriter().write(1);

// Inline literals, and the classes programs write their sources as.
class Counter {
  n = 0;
  end: number;
  constructor(end: number) {
    this.end = end;
  }
  start() {
    this.n = 5;
  }
  pull(controller: any) {
    if (this.n < this.end) controller.enqueue(this.n++);
    else controller.close();
  }
}
const seen: number[] = [];
for await (const n of new ReadableStream(new Counter(8)) as any) seen.push(n);
console.log("a class instance as the source", seen);

class Collector {
  parts: string[] = [];
  write(chunk: string) {
    this.parts.push(chunk);
  }
  close() {
    this.parts.push("end");
  }
}
const collector = new Collector();
class Doubler {
  #count = 0;
  transform(chunk: number, controller: any) {
    this.#count++;
    controller.enqueue(`${chunk * 2}`);
  }
  flush(controller: any) {
    controller.enqueue(`${this.#count} chunks`);
  }
}
await new ReadableStream({
  n: 1,
  pull(controller: any) {
    if (this.n > 3) controller.close();
    else controller.enqueue(this.n++);
  },
} as any)
  .pipeThrough(new TransformStream(new Doubler() as any))
  .pipeTo(new WritableStream(collector as any));
console.log("instances through a pipe", collector.parts);

class Subclass extends ReadableStream {
  constructor(from: any) {
    super(from);
  }
}
const inner: any = {
  value: "subclass",
  start(this: any, controller: any) {
    controller.enqueue(this.value);
    controller.close();
  },
};
console.log((await new Subclass(inner).getReader().read()).value);
process.exit(0);
