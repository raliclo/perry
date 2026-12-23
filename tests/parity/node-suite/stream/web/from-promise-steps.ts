// ReadableStream.from awaits a step and its value, for sync and async iterators.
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
process.exit(0);
