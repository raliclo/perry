// The callbacks of write() and end() on a socket of tls.createServer, their
// order, 'drain' and 'finish', and what the two calls return.
import net from "node:net";
import tls from "node:tls";
import { readFileSync } from "node:fs";

const fixture = (name: string) => readFileSync(new URL(`../fixtures/${name}`, import.meta.url));
const cert = fixture("localhost-cert.pem");
const key = fixture("localhost-key.pem");

async function run(name: string, handler: (socket: any, log: (text: string) => void) => void, request?: string) {
  const seen: string[] = [];
  const log = (text: string) => void seen.push(text);
  const server = tls.createServer({ cert, key }, (socket) => {
    socket.on("error", (error: any) => log(`error ${error.code}`));
    handler(socket, log);
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as net.AddressInfo;
  const client = tls.connect({ port, host: "127.0.0.1", rejectUnauthorized: false });
  let received = "";
  client.on("data", (data) => (received += data.toString("latin1")));
  client.on("error", () => {});
  if (request) client.end(request);
  const closed = new Promise<string>((resolve) => client.on("close", () => resolve("closed")));
  const outcome = await Promise.race([closed, new Promise((resolve) => setTimeout(resolve, 3000, "still open"))]);
  await new Promise((resolve) => setTimeout(resolve, 20));
  const text = received.length > 40 ? `${received.length} characters` : JSON.stringify(received);
  console.log(`${name}: ${outcome}, client got ${text}`);
  for (const line of seen) console.log("  ", line);
  client.destroy();
  server.close();
}

const done = (log: (text: string) => void, name: string) => (error?: any) =>
  log(`${name} ${error ? error.code : "ok"}`);

await run("in the handler and later", (socket, log) => {
  log(`returned ${socket.write("hello ", done(log, "first"))}`);
  setTimeout(() => socket.write("again", () => { log("second ok"); socket.end(); }), 20);
});
// The program of #18185: the socket is ended in the callback.
await run("end in the callback", (socket, log) => {
  socket.write("hello", () => { log("write callback"); socket.end(); });
});
await run("empty writes keep their place", (socket, log) => {
  socket.write("", done(log, "empty 1"));
  socket.write("a", done(log, "a"));
  socket.write("", done(log, "empty 2"));
  socket.write("b", () => { log("b ok"); socket.end(); });
});
await run("not called in the write", (socket, log) => {
  let returned = false;
  socket.write("x", () => { log(`after the return ${returned}`); socket.end(); });
  returned = true;
});
await run("encodings", (socket, log) => {
  socket.write("68656c6c6f", "hex", done(log, "hex"));
  socket.write("IHdvcmxk", "base64", done(log, "base64"));
  socket.end("\u00e9", "latin1", done(log, "end"));
});
await run("end with a callback only", (socket, log) => {
  socket.on("finish", () => log("finish"));
  log(`same socket ${socket.end(done(log, "end")) === socket}`);
});
await run("end with data", (socket, log) => {
  socket.write("one ", done(log, "one"));
  socket.end("two", done(log, "end"));
});
await run("write after end", (socket, log) => {
  socket.end();
  log(`returned ${socket.write("late", done(log, "late"))}`);
});
await run("one error for the callback and the event", (socket, log) => {
  let first: any;
  socket.on("error", (error: any) => log(`same object ${error === first}`));
  socket.end();
  socket.write("late", (error: any) => { first = error; log(`late ${error.code}`); });
  log(`again ${socket.write("later", done(log, "later"))}`);
});
await run("write after destroy", (socket, log) => {
  socket.destroy();
  log(`returned ${socket.write("late", done(log, "late"))}`);
});
await run("write in a close listener", (socket, log) => {
  socket.on("close", () => log(`returned ${socket.write("late", done(log, "late"))}`));
  socket.destroy();
});
await run("end twice", (socket, log) => {
  socket.on("finish", () => { log("finish"); socket.end(done(log, "third")); });
  socket.end(done(log, "first"));
  socket.end(done(log, "second"));
});
await run("end with data after end", (socket, log) => {
  socket.end(done(log, "first"));
  socket.end("more", done(log, "second"));
});
await run("drain", (socket, log) => {
  const chunk = Buffer.alloc(1 << 20, "x");
  log(`returned ${socket.write(chunk, done(log, "large"))}`);
  socket.once("drain", () => { log("drain"); socket.end(); });
});
await run("after the client's end", (socket, log) => {
  socket.on("data", () => {});
  for (const name of ["end", "finish", "close"]) socket.on(name, () => log(name));
}, "question");
await run("write after both ended", (socket, log) => {
  socket.on("data", () => {});
  socket.on("finish", () => log(`returned ${socket.write("late", done(log, "late"))}`));
}, "question");
process.exit(0);
