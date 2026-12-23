// The closed promise of a tee branch's reader settles, and a branch can be
// tee'd again: every leaf gets all chunks, the close or the error.
const settle = (promise: Promise<any>) => {
  let timer: any;
  const late = new Promise((resolve) => (timer = setTimeout(resolve, 500, "HANGS")));
  return Promise.race([promise.then((v) => v ?? "undefined", (e) => `rejects ${e.message}`), late]).finally(() => clearTimeout(timer));
};
const read = async (stream: any) => {
  const chunks: any[] = [];
  for await (const chunk of stream) chunks.push(chunk);
  return chunks.join("");
};
const bytes = (n: number) => new Uint8Array([48 + n]);
type Make = (count: number, fail?: boolean) => ReadableStream;
const pulled = (hwm: number): Make => (count, fail) => {
  let i = 0;
  return new ReadableStream({
    pull(c) {
      if (i < count) c.enqueue(i++);
      else if (fail) throw new Error("pull failed");
      else c.close();
    },
  }, { highWaterMark: hwm });
};
const sources: Record<string, Make> = {
  "pull 0": pulled(0),
  "pull 1": pulled(1),
  start: (count, fail) => new ReadableStream({
    start(c) {
      for (let i = 0; i < count; i++) c.enqueue(i);
      if (fail) setTimeout(() => c.error(new Error("start failed")), 5);
      else c.close();
    },
  }),
  late: (count, fail) => new ReadableStream({
    async start(c) {
      for (let i = 0; i < count; i++) {
        await new Promise((resolve) => setTimeout(resolve, 2));
        c.enqueue(i);
      }
      if (fail) c.error(new Error("late failed"));
      else c.close();
    },
  }),
  from: (count, fail) => (ReadableStream as any).from((async function* () {
    for (let i = 0; i < count; i++) yield i;
    if (fail) throw new Error("generator failed");
  })()),
  bytes: (count, fail) => {
    let i = 0;
    return new ReadableStream({
      type: "bytes",
      pull(c: any) {
        if (i < count) c.enqueue(bytes(i++));
        else if (fail) c.error(new Error("bytes failed"));
        else c.close();
      },
    } as any);
  },
};
for (const [name, make] of Object.entries(sources)) {
  for (const fail of [false, true]) {
    const label = `${name}${fail ? " failing" : ""}`;
    const readers = make(2, fail).tee().map((branch) => branch.getReader());
    const closed = Promise.all(readers.map((reader) => settle(reader.closed)));
    for (const reader of readers) for (let done = false; !done; ) done = await reader.read().then((r) => r.done, () => true);
    console.log(label, "closed", (await closed).join());

    const [a, b] = make(3, fail).tee();
    const [c, d] = b.tee();
    const [e, f] = d.tee();
    console.log(label, "all leaves", (await Promise.all([a, c, e, f].map((leaf) => settle(read(leaf))))).join());
    const [g, h] = make(3, fail).tee();
    const [i, j] = h.tee();
    console.log(label, "inner only", (await Promise.all([i, j].map((leaf) => settle(read(leaf))))).join(), await settle(read(g)));
  }
}
const clone = new Response(new Blob(["clone of a clone"]).stream()).clone();
const again = clone.clone();
console.log((await Promise.all([again, clone].map((response) => settle(response.text())))).join());
const log: string[] = [];
const [k, l] = new ReadableStream({ pull: (c) => c.enqueue(1), cancel: (reason) => void log.push(JSON.stringify(reason)) }).tee();
const [m, n] = l.tee();
await Promise.all([k.cancel("k"), m.cancel("m"), n.cancel("n")]);
console.log("cancelled", log.join());
