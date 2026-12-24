// 'drain' of a request comes before the callbacks of the writes it stands for,
// and a write made in its listener is not one of them.
import http from "node:http";
import type { AddressInfo } from "node:net";

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const server = http.createServer((request, response) => {
  request.on("end", () => response.end());
  request.resume();
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve()));
const port = (server.address() as AddressInfo).port;

type Case = { sizes: number[]; connected?: boolean; onDrain?: "write" | "destroy" };
const cases: Record<string, Case> = {
  "one large": { sizes: [200_000] },
  "large and small": { sizes: [200_000, 10] },
  "small and large": { sizes: [10, 200_000] },
  "small": { sizes: [10] },
  "on an open connection": { sizes: [200_000, 10], connected: true },
  "writes in 'drain'": { sizes: [200_000], onDrain: "write" },
  "destroys in 'drain'": { sizes: [200_000], onDrain: "destroy" },
};
for (const [name, { sizes, connected, onDrain }] of Object.entries(cases)) {
  const seen: string[] = [];
  const request = http.request({ host: "127.0.0.1", port, method: "POST", agent: false });
  const closed = new Promise<void>((resolve) => request.on("close", () => resolve()));
  request.on("response", (response) => { response.resume(); });
  request.on("error", (error: any) => seen.push(`error ${error.code}`));
  const write = (label: string, size: number) =>
    request.write(Buffer.alloc(size, 97), (error: any) => seen.push(`${label} ${error?.code ?? "sent"}`));
  if (connected) {
    write("first", 1);
    await wait(30);
  }
  request.on("drain", () => {
    seen.push("drain");
    if (onDrain === "write") write("late", 1);
    if (onDrain === "destroy") request.destroy();
  });
  const more = sizes.map((size, i) => write(`write ${i}`, size));
  await wait(60);
  if (onDrain !== "destroy") request.end();
  await closed;
  console.log(`${name}: ${more.join()} | ${seen.join(", ")}`);
}
process.exit(0);
