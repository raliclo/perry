import { EventEmitter } from "node:events";
class E extends EventEmitter { n = 0 }
class F extends E { m = 0 }
class S0 { n = 0 }
const kind = process.argv[2], op = process.argv[3], N = Number(process.argv[4]);
let sink: any = 0;
const make = (): any => kind === "plain" ? new EventEmitter() : kind === "sub" ? new E() : new F();
const f = (v: number) => { sink = v };
const g = (v: number) => { sink = v + 1 };
const h = (v: number) => { sink = v + 2 };
function run(op: string, N: number) {
  if (op === "class") { for (let i = 0; i < N; i++) sink = new S0(); return }
  if (op === "new") {
    if (kind === "plain") for (let i = 0; i < N; i++) sink = new EventEmitter();
    else if (kind === "sub") for (let i = 0; i < N; i++) sink = new E();
    else for (let i = 0; i < N; i++) sink = new F();
    return;
  }
  if (op === "newon") { for (let i = 0; i < N; i++) { const e = make(); e.on("x", f); sink = e } return }
  if (op === "newonclosure") { for (let i = 0; i < N; i++) { const e = make(); e.on("x", (v: number) => { e.n += v }); e.emit("x", 1); sink = e } return }
  if (op === "newon2") { for (let i = 0; i < N; i++) { const e = make(); e.on("x", f); e.on("y", f); sink = e } return }
  if (op === "make") { for (let i = 0; i < N; i++) sink = make(); return }
  const e = make();
  if (op === "emit0") { for (let i = 0; i < N; i++) e.emit("x", i); return }
  if (op === "emit1") { e.on("x", f); for (let i = 0; i < N; i++) e.emit("x", i); return }
  if (op === "emit3") { e.on("x", f); e.on("x", g); e.on("x", h); for (let i = 0; i < N; i++) e.emit("x", i); return }
  if (op === "onoff") { for (let i = 0; i < N; i++) { e.on("x", f); e.removeListener("x", f) } return }
  if (op === "onoff2") { e.on("y", g); for (let i = 0; i < N; i++) { e.on("x", f); e.removeListener("x", f) } return }
  if (op === "once") { for (let i = 0; i < N; i++) { e.once("x", f); e.emit("x", i) } return }
  if (op === "count") { e.on("x", f); for (let i = 0; i < N; i++) sink = e.listenerCount("x"); return }
  throw new Error(op);
}
run(op, N);
if (sink === 12345.5) console.log(sink);
