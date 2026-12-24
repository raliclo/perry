// What write() refuses, and what it returns once the stream has ended or failed.
import { createPrivateKey, createSecretKey, generateKeyPairSync, webcrypto } from "node:crypto";
import { PassThrough, Transform, Writable } from "node:stream";

const got: string[] = [];
const sink = (objectMode = false) =>
  new Writable({ objectMode, write(chunk, _enc, cb) { got.push(typeof chunk); cb(); } });

function attempt(label: string, stream: Writable, chunk: any, ...rest: any[]) {
  try {
    console.log(label, (stream as any).write(chunk, ...rest));
  } catch (err: any) {
    console.log(label, err.name, err.code);
  }
}

async function main() {
  const secret = createSecretKey(Buffer.from("0123456789abcdef"));
  const pair = generateKeyPairSync("ed25519");
  const pem = pair.privateKey.export({ type: "pkcs8", format: "pem" });
  const web = await webcrypto.subtle.importKey("raw", Buffer.alloc(16), "AES-GCM", true, ["encrypt"]);
  const keys: [string, any][] = [
    ["secret", secret], ["public", pair.publicKey], ["private", createPrivateKey(pem)], ["web", web],
  ];
  for (const [name, key] of keys) {
    attempt(`${name} key`, sink(), key);
    attempt(`${name} key, object mode`, sink(true), key);
    attempt(`${name} key, pass`, new PassThrough(), key);
  }
  for (const [name, chunk] of [
    ["string", "a"], ["empty", ""], ["buffer", Buffer.from("a")], ["bytes", new Uint8Array(2)],
    ["floats", new Float64Array(1)], ["view", new DataView(new ArrayBuffer(2))], ["array buffer", new ArrayBuffer(2)],
    ["number", 1], ["undefined", undefined], ["null", null], ["object", {}],
  ] as [string, any][]) {
    attempt(name, sink(), chunk);
    attempt(`${name}, encoding`, sink(), chunk, "utf8");
  }
  console.log(got.join());

  // The return value of a write that fails at once, with and without autoDestroy.
  for (const autoDestroy of [true, false]) {
    const bad = new Writable({ autoDestroy, write(_c, _e, cb) { cb(new Error("no")); } });
    bad.on("error", (err) => console.log("error", autoDestroy, err.message));
    attempt(`failed ${autoDestroy}`, bad, "a");
    attempt(`failed again ${autoDestroy}`, bad, "a");
    await new Promise((done) => setTimeout(done, 2));
  }
  const own: Writable = new Writable({ write(_c, _e, cb) { own.destroy(new Error("own")); cb(); } });
  own.on("error", (err) => console.log("error", err.message));
  attempt("destroyed in write", own, "a");
  await new Promise((done) => setTimeout(done, 2));

  // A write after end(), also while a flush is still running.
  const late = sink();
  late.on("error", (err: any) => console.log("late error", err.code));
  late.end();
  attempt("late", late, "a", (err: any) => console.log("late callback", err.code));
  let done = () => {};
  const flushing = new Transform({ transform(c, _e, cb) { cb(null, c); }, flush(cb) { done = cb; } });
  flushing.on("error", (err: any) => console.log("flush error", err.code));
  flushing.resume();
  flushing.end("x");
  await new Promise((r) => setTimeout(r, 2));
  attempt("while flushing", flushing, "a", (err: any) => console.log("flush callback", err.code));
  done();
  await new Promise((r) => setTimeout(r, 2));
  console.log(late.destroyed, flushing.destroyed);
}

main();
