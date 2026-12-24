// The source ends in the same turn in which its last chunk fails: the
// destination does not finish, nor does what it is piped into.
import { PassThrough, Readable, Transform, Writable, pipeline } from "node:stream";

const log = (name: string, stream: any) => {
  const seen: string[] = [];
  for (const event of ["error", "finish", "end", "close"]) stream.on(event, (e: any) => seen.push(e ? event + " " + e.message : event));
  setTimeout(() => console.log(name + ":", seen.join(", "), "| writableFinished", stream.writableFinished), 50);
  return stream;
};
const fail = (_chunk: any, _encoding: any, done: any) => done(new Error("failed"));

Readable.from(["x"]).pipe(log("writable", new Writable({ write: fail })));
Readable.from(["x"]).pipe(log("transform", new Transform({ transform: fail }))).pipe(log("after the transform", new PassThrough())).resume();
Readable.from(["x"]).pipe(log("late failure", new Transform({ transform: (c, e, done) => setImmediate(fail, c, e, done) })));
pipeline(Readable.from(["x"]), new Transform({ transform: fail }), new PassThrough().resume(), (error) => console.log("pipeline 3:", error?.message));
pipeline(Readable.from(["x"]), new Transform({ transform: fail, flush: () => console.log("flush ran") }), (error) => console.log("pipeline 2:", error?.message));
