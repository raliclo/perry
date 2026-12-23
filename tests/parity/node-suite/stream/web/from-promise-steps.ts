// ReadableStream.from awaits a step and its value, for sync and async
// iterators, and cancelling both branches of a tee closes the iterator.
const read = async (stream: any) => {
  const chunks: any[] = [];
  for await (const chunk of stream) chunks.push(chunk instanceof Promise ? "a promise" : chunk);
  return chunks.join();
};
const later = <T>(value: T) => new Promise<T>((resolve) => setTimeout(resolve, 1, value));
const from = (kind: symbol, next: (i: number) => any) =>
  (ReadableStream as any).from({ [kind]: () => { let i = 0; return { next: () => next(i++) }; } });
for (const kind of [Symbol.asyncIterator, Symbol.iterator]) {
  const label = kind.description;
  console.log(label, "plain", await read(from(kind, (i) => ({ done: i > 1, value: i }))));
  console.log(label, "promised value", await read(from(kind, (i) => ({ done: i > 1, value: Promise.resolve(i) }))));
  console.log(label, "late value", await read(from(kind, (i) => ({ done: i > 1, value: later(i) }))));
  console.log(label, "promised step", await read(from(kind, (i) => Promise.resolve({ done: i > 1, value: i }))));
  console.log(label, "both", await read(from(kind, (i) => later({ done: i > 1, value: later(i) }))));
  console.log(label, "rejected value", await read(from(kind, (i) => ({ done: false, value: Promise.reject(new Error("no " + i)) }))).catch((e) => e.message));
}

const log: any[] = [];
async function* generator() {
  try {
    for (let i = 0; ; i++) yield i;
  } finally {
    log.push("finally");
  }
}
const sources: Record<string, () => ReadableStream> = {
  from: () => (ReadableStream as any).from(generator()),
  plain: () => new ReadableStream({ pull: (c) => c.enqueue(1), cancel: (reasons) => void log.push(reasons) }),
  failing: () => new ReadableStream({ pull: (c) => c.enqueue(1), cancel: () => Promise.reject(new Error("cancel failed")) }),
};
for (const [name, make] of Object.entries(sources)) {
  const [a, b] = make().tee();
  const readers = [a.getReader(), b.getReader()];
  for (const reader of readers) await reader.read();
  const first = readers[1].cancel("B");
  await later(0);
  console.log(name, "one cancelled", JSON.stringify(log.splice(0)));
  const results = await Promise.allSettled([readers[0].cancel("A"), first]);
  console.log(name, "both cancelled", JSON.stringify(log.splice(0)), results.map((r: any) => r.reason?.message ?? String(r.value)).join());
}
