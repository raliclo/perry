// An iterator takes no chunk of a stream that was destroyed before it ended, not even a buffered one.
import { PassThrough, Readable } from "node:stream";

async function take(label: string, stream: Readable, each: (chunk: string, n: number) => void) {
  const seen: string[] = [];
  let end = "end";
  try {
    for await (const chunk of stream) {
      seen.push(String(chunk));
      each(String(chunk), seen.length);
    }
  } catch (err: any) {
    end = `${err.code ?? err.name}: ${err.message}`;
  }
  console.log(label, seen.join(), end, stream.destroyed, stream.listenerCount("data"));
}

function filled(...chunks: string[]) {
  const stream = new Readable({ read() {} });
  for (const chunk of chunks) stream.push(chunk);
  return stream;
}

const churn = () => {
  const kept: object[] = [];
  for (let i = 0; i < 20000; i++) kept.push({ i, text: `t${i}` });
  return kept.length;
};

async function main() {
  const cut = filled("a", "b", "c");
  await take("destroyed in the loop", cut, () => cut.destroy());
  const failed = filled("a", "b", "c");
  await take("destroyed with an error", failed, () => failed.destroy(new Error("cut")));
  const before = filled("a", "b");
  before.on("error", () => {});
  before.destroy(new Error("early"));
  await take("destroyed before the loop", before, () => {});
  const silent = filled("a", "b");
  silent.destroy();
  await take("destroyed, no error", silent, () => {});

  const ended = filled("a", "b");
  ended.push(null);
  await take("ended", ended, () => {});
  const churned = filled("a", "b", "c", "d");
  churned.push(null);
  await take("collections in the loop", churned, () => churn());

  const pass = new PassThrough({ objectMode: true });
  const it = pass[Symbol.asyncIterator]();
  const pulls = [it.next(), it.next(), it.next()];
  pass.write("one");
  setTimeout(() => pass.destroy(new Error("cut")), 2);
  for (const pull of pulls) {
    console.log(await pull.then((r) => `${r.value} ${r.done}`, (err) => err.message));
  }
}

main();
