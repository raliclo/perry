// `new Response(request)` and `new Request(url, { body: request })` over a
// server request carry its whole body, whenever it arrives.
import http from "node:http";
import net from "node:net";

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const bodies: Record<string, (request: any) => Promise<ArrayBuffer>> = {
  "/response": (request) => new Response(request).arrayBuffer(),
  "/request": (request) =>
    new Request("http://a/", { method: "POST", body: request, duplex: "half" } as any).arrayBuffer(),
};
const server = http.createServer(async (request, response) => {
  const [, name, late] = request.url!.split("/");
  if (late === "tick") await null;
  else if (late === "turn") await new Promise((resolve) => setImmediate(resolve));
  else if (late) await wait(15);
  const bytes = Buffer.from(await bodies[`/${name}`](request));
  let sum = 0;
  for (const byte of bytes) sum = (sum * 31 + byte) >>> 0;
  response.end(`${bytes.length} ${sum}`);
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));

const post = (path: string, body: Buffer, parts: number) =>
  new Promise<string>(async (resolve) => {
    const socket = net.connect((server.address() as any).port, "127.0.0.1");
    let text = "";
    socket.on("data", (chunk) => (text += chunk));
    socket.on("close", () => resolve(text.slice(text.indexOf("\r\n\r\n") + 4)));
    const head = `POST ${path} HTTP/1.1\r\nHost: a\r\nConnection: close\r\nContent-Length: ${body.length}\r\n\r\n`;
    if (parts === 0) return void socket.write(Buffer.concat([Buffer.from(head), body]));
    socket.write(head);
    const size = Math.ceil(body.length / parts);
    for (let at = 0; at < body.length; at += size) {
      await wait(5);
      socket.write(body.subarray(at, at + size));
    }
  });
for (const size of [5, 1000, 200_000]) {
  const body = Buffer.from(Array.from({ length: size }, (_, i) => (i * 7) & 255));
  for (const path of ["/response", "/request"])
    for (const late of ["", "/tick", "/turn", "/late"])
      for (const parts of [0, 1, 4]) console.log(path + late, parts, await post(path + late, body, parts));
}
server.close();
process.exit(0);
