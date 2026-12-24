// setDefaultEncoding() decides how a string written without an encoding is
// read, on every kind of writable stream, and refuses a name Buffer does not know.
import { once } from "node:events";
import { createCipheriv, createHash, createHmac } from "node:crypto";
import * as net from "node:net";
import { Duplex, Transform, Writable } from "node:stream";
import { createGzip, gunzipSync } from "node:zlib";

const attempt = (label: string, run: () => unknown) => {
  try {
    console.log(label, run());
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message);
  }
};
const show = (label: string) => (chunk: any, encoding: any, done: () => void) => {
  console.log(label, Buffer.isBuffer(chunk) ? chunk.toString("hex") : chunk, encoding);
  done();
};
const streams: [string, any][] = [
  ["Writable", new Writable({ write: show("Writable got") })],
  ["strings", new Writable({ decodeStrings: false, write: show("strings got") })],
  ["objects", new Writable({ objectMode: true, write: show("objects got") })],
  ["Duplex", new Duplex({ read() {}, write: show("Duplex got") })],
  ["Transform", new Transform({ transform: show("Transform got") })],
];
for (const [label, stream] of streams) {
  attempt(label + " returns the stream:", () => stream.setDefaultEncoding("HEX") === stream);
  console.log(label, "state:", stream._writableState.defaultEncoding);
  stream.write("6b65");
  stream.write("6b65", "utf8");
  stream.write("6b65", null);
  stream.write("6b65", () => {});
  for (const encoding of ["nope", "", "buffer", undefined, null, 5, {}]) {
    attempt(label + " refuses:", () => stream.setDefaultEncoding(encoding));
  }
  stream.end("6162");
}

const objects = new Writable({ objectMode: true, write: show("as given:") }) as any;
objects.write("s", 5);
objects.write("s", "nope");
objects.write(Buffer.from("b"), "x");

const ended = new Writable({ write: show("never") }) as any;
ended.on("error", (error: any) => console.log("ended:", error.code));
ended.end();
attempt("ended, unknown encoding:", () => ended.write("a", "nope"));

const read = async (stream: any) => {
  const chunks: Buffer[] = [];
  stream.setDefaultEncoding("hex");
  stream.on("data", (chunk: Buffer) => chunks.push(chunk));
  stream.end("6b65");
  await once(stream, "end");
  return Buffer.concat(chunks);
};
console.log("Hash:", (await read(createHash("sha256"))).toString("hex"));
console.log("Hmac:", (await read(createHmac("sha256", "k"))).toString("hex"));
console.log("Cipher:", (await read(createCipheriv("aes-128-ecb", Buffer.alloc(16), null))).toString("hex"));
console.log("Gzip:", gunzipSync(await read(createGzip())).toString());

const server = net.createServer((peer) => {
  let got = "";
  peer.on("data", (chunk) => (got += chunk.toString("hex")));
  peer.on("end", () => {
    console.log("socket sent:", got);
    peer.end();
    server.close();
  });
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
const socket = net.connect((server.address() as net.AddressInfo).port, "127.0.0.1");
await once(socket, "connect");
attempt("socket returns itself:", () => socket.setDefaultEncoding("hex") === socket);
attempt("socket refuses:", () => socket.setDefaultEncoding("nope" as any));
attempt("socket refuses:", () => (socket as any).setDefaultEncoding());
socket.write("6b65");
socket.write("6b65", "latin1");
socket.write(Buffer.from("q"), "buffer" as any);
attempt("socket, text as buffer:", () => socket.write("q", "buffer" as any));
socket.end("6162");
