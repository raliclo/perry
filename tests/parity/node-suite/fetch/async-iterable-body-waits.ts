// A Response body and a node:http response given as async generators that wait on
// timers arrive whole.
import { createServer } from "node:http";
import { Readable } from "node:stream";

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const encoder = new TextEncoder();
async function* parts() {
  yield encoder.encode("x");
  await wait(3);
  yield encoder.encode("y");
  await wait(1);
  yield encoder.encode("z");
}
async function* breaks() {
  yield encoder.encode("x");
  await wait(3);
  throw new RangeError("late");
}
async function show(label: string, run: () => any) {
  try {
    console.log(label, await run());
  } catch (e: any) {
    console.log(label, e.name, e.message, e.cause?.name, e.cause?.message);
  }
}

const server = createServer((_request, response) => {
  Readable.fromWeb((ReadableStream as any).from(parts())).pipe(response);
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
const url = `http://127.0.0.1:${(server.address() as any).port}/`;
await show("response", () => new Response(parts() as any).text());
await show("response breaks", () => new Response(breaks() as any).text());
await show("response body", async () => {
  let text = "";
  for await (const part of new Response(parts() as any).body as any) text += new TextDecoder().decode(part);
  return text;
});
await show("http response", () => fetch(url).then((r) => r.text()));
server.close();
