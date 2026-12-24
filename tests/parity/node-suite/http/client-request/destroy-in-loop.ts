// A client response that the body of its loop destroys keeps the error given
// there, or none: a second loop reports that. One that only `break` leaves
// reports ECONNRESET.
import http from "node:http";
import net from "node:net";

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const server = http.createServer(async (request, response) => {
  response.write("a");
  await wait(20);
  response.write("b");
  await wait(20);
  response.end("c");
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve()));
const port = (server.address() as net.AddressInfo).port;
const get = () =>
  new Promise<any>((resolve) => http.get({ port, host: "127.0.0.1" }, resolve).on("error", () => {}));
async function again(response: any) {
  try {
    let text = "";
    for await (const chunk of response) text += chunk;
    return `ends "${text}"`;
  } catch (error: any) {
    return `throws ${error.code} ${error.message}`;
  }
}
for (const how of ["break", "destroy()", "destroy(own)"]) {
  for (const ms of [0, 10]) {
    const response = await get();
    response.on("error", () => {});
    for await (const _ of response) {
      if (how === "destroy()") response.destroy();
      if (how === "destroy(own)") response.destroy(new Error("own"));
      break;
    }
    if (ms) await wait(ms);
    // The destroy of a bare `break` is not done yet at this point.
    const state = how === "break" && !ms ? "" : `${response.destroyed} ${response.errored?.message}`;
    console.log(how, ms, state, "| again:", await again(response));
  }
}
process.exit(0);
