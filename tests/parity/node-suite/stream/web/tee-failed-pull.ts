// A pull that throws or rejects errors both branches of a tee, as controller.error()
// does: every reader of a branch rejects.
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
const show = async (l: string, p: Promise<any>) => console.log(l, await Promise.race([p.then((v) => "ok " + JSON.stringify(v), (e) => "rejects " + e.message), wait(500).then(() => "hangs")]));
const enc = new TextEncoder();
const gen = () => (ReadableStream as any).from((async function* () { yield enc.encode("a"); await wait(2); throw new Error("late"); })());
const pull = () => { let n = 0; return new ReadableStream({ async pull(c) { if (n++) { await wait(2); throw new Error("pull"); } c.enqueue(enc.encode("a")); } }, { highWaterMark: 0 } as any); };
const ctl = () => new ReadableStream({ async start(c) { c.enqueue(enc.encode("a")); await wait(2); c.error(new Error("ctl")); } });
const all = async (s: any) => { let n = 0; for await (const _ of s) n++; return n; };
for (const [name, make] of [["from", gen], ["pull", pull], ["error()", ctl]] as [string, () => any][]) {
  { const [a, b] = make().tee(); await Promise.all([show(name + " tee iterate a", all(a)), show(name + " tee iterate b", all(b))]); }
  { const [a, b] = make().tee(); await Promise.all([show(name + " tee text a", new Response(a).text()), show(name + " tee text b", new Response(b).text())]); }
  { const r = new Response(make()), c = r.clone(); await show(name + " clone", c.text()); await show(name + " original", r.text()); }
}
