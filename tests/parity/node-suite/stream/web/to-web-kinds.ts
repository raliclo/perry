// What toWeb() returns is a real web stream in a program that names no web
// stream class: its tag, constructor and methods, read through `any`, a
// parameter and a property.
import * as stream from "node:stream";
import { Duplex, PassThrough, Readable, Writable } from "node:stream";

const members: Record<string, string[]> = {
  readable: ["cancel", "getReader", "pipeThrough", "pipeTo", "tee", "values"],
  writable: ["abort", "close", "getWriter"],
};
function describe(label: string, value: any, kind: string) {
  const methods = members[kind].map((name) => `${name}:${typeof value[name]}`).join(" ");
  console.log(label, String(value), value.constructor.name, value.locked, typeof value[Symbol.asyncIterator], methods);
}
const discard = () => new Writable({ write: (_chunk, _encoding, done) => done() });
const pair = () => Duplex.toWeb(new PassThrough()) as any;
const makers: [string, () => any, string][] = [
  ["Readable", () => Readable.toWeb(Readable.from(["a"])), "readable"],
  ["Writable", () => Writable.toWeb(discard()), "writable"],
  ["Duplex.readable", () => pair().readable, "readable"],
  ["Duplex.writable", () => pair().writable, "writable"],
  ["namespace", () => (stream as any).Readable.toWeb(Readable.from(["a"])), "readable"],
  ["extracted", () => { const { toWeb } = Readable as any; return toWeb(Readable.from(["a"])); }, "readable"],
];
for (const [name, make, kind] of makers) {
  const value: any = make();
  describe(`${name} any`, value, kind);
  const box: any = { inner: make() };
  describe(`${name} property`, box.inner, kind);
}
const typed = Readable.toWeb(Readable.from(["a"]));
console.log("typed", String(typed), typeof typed.pipeTo, typeof typed.tee, typed.locked);

const source = (): any => {
  let i = 0;
  return Readable.toWeb(new Readable({ read() { this.push(i++ < 3 ? Buffer.from("ab") : null); } }));
};
const collect = (out: string[]): any =>
  Writable.toWeb(new Writable({ write(chunk, _encoding, done) { out.push(String(chunk)); done(); } }));
const read = async (web: any) => {
  let text = "";
  for await (const chunk of web) text += Buffer.from(chunk).toString();
  return text;
};
const out: string[] = [];
await source().pipeTo(collect(out));
console.log("pipeTo", out.join());
const [left, right] = source().tee();
console.log("tee", await Promise.all([read(left), read(right)]));
const sink = collect([]);
await sink.close();
console.log("close", sink.locked);
