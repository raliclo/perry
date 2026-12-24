// map, filter, flatMap, take and drop over a Readable whose data comes later.
import http from "node:http";
import { PassThrough, Readable } from "node:stream";

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const numbers = (count = 6) => {
  const source = new Readable({ objectMode: true, read() {} });
  (async () => {
    for (let i = 1; i <= count && !source.destroyed; i++) {
      await wait(3);
      source.push(i);
    }
    if (!source.destroyed) source.push(null);
  })();
  return source;
};
const all = async (source: AsyncIterable<any>) => {
  const seen: any[] = [];
  for await (const value of source) seen.push(value);
  return seen;
};
const attempt = async (label: string, call: () => Promise<unknown>) => {
  try {
    console.log(label, JSON.stringify(await call()));
  } catch (error: any) {
    console.log(label, "rejected", error.name, error.message);
  }
};
await attempt("map", () => all(numbers().map((n) => n * 2)));
await attempt("map, async", () => all(numbers().map(async (n) => (await wait(1), n * 2))));
await attempt("filter", () => all(numbers().filter((n) => n % 2)));
await attempt("filter, async", () => all(numbers().filter(async (n) => n > 3)));
await attempt("flatMap, array", () => all(numbers(3).flatMap((n) => [n, -n])));
await attempt("flatMap, empty", () => all(numbers(4).flatMap((n) => (n % 2 ? [n] : []))));
await attempt("flatMap, generator", () =>
  all(numbers(3).flatMap(async function* (n: number) {
    yield n;
    await wait(1);
    yield n * 10;
  })));
await attempt("flatMap, Readable", () => all(numbers(2).flatMap((n) => Readable.from([n, n]))));
await attempt("take", () => all(numbers().take(2)));
await attempt("take more", () => all(numbers(2).take(5)));
await attempt("take none", () => all(numbers().take(0)));
await attempt("drop", () => all(numbers().drop(4)));
await attempt("drop all", () => all(numbers(2).drop(5)));
await attempt("chain", () =>
  all(numbers(10).filter((n) => n % 2).map((n) => n * n).drop(1).take(2)));
await attempt("to a consumer", () =>
  numbers(4).map((n) => n + 1).reduce((sum: number, n: number) => sum + n, 0));
await attempt("bytes", async () => {
  const source = new PassThrough();
  setTimeout(() => source.write("ab"), 3);
  setTimeout(() => source.end("cd"), 8);
  return all(source.map((chunk) => String(chunk).toUpperCase()));
});
await attempt("callback throws", () =>
  all(numbers().map((n) => {
    if (n === 3) throw new Error("three");
    return n;
  })));
await attempt("callback rejects", () =>
  all(numbers().filter(async () => Promise.reject(new Error("no")))));
await attempt("source fails", () => {
  const source = numbers();
  setTimeout(() => source.destroy(new Error("boom")), 8);
  return all(source.map((n) => n));
});
const closing = (log: string[]) =>
  async function* (n: number) {
    try {
      yield n;
      yield -n;
    } finally {
      await wait(1);
      log.push(`closed ${n}`);
    }
  };
await attempt("flatMap, break", async () => {
  const log: string[] = [];
  const source = numbers();
  for await (const n of source.flatMap(closing(log))) {
    log.push(`got ${n}`);
    break;
  }
  await wait(10);
  return [log, source.destroyed];
});
await attempt("flatMap, take", async () => {
  const log: string[] = [];
  const source = numbers();
  const seen = await all(source.flatMap(closing(log)).take(1));
  await wait(10);
  return [seen, log, source.destroyed];
});
const several = async (result: Readable) => {
  const iterator = result[Symbol.asyncIterator]();
  const results = await Promise.all([1, 2, 3, 4].map(() => iterator.next()));
  return results.map((result) => (result.done ? "done" : result.value));
};
await attempt("take, four at once", () => several(numbers().take(2)));
await attempt("flatMap, four at once", () => several(numbers().flatMap((n) => [n, -n])));
await attempt("an array", () => all(Readable.from([1, 2, 3]).map((n) => n + 1)));

const server = http.createServer(async (request, response) => {
  let length = 0;
  for await (const chunk of (request as any).map((chunk: Buffer) => chunk)) length += chunk.length;
  response.end(String(length));
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
const url = `http://127.0.0.1:${(server.address() as any).port}`;
const answer = await fetch(url, { method: "POST", body: Buffer.alloc(100_000, 97) });
console.log("request", await answer.text());
server.close();
process.exit(0);
