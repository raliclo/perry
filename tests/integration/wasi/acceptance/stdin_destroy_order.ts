import * as net from "node:net";

// A socket destroyed with an error from a `process.stdin` listener emits
// 'error' before 'close', as on Node.
const server = net.createServer(peer => {
  peer.on("error", () => {});
});
server.listen(0, "127.0.0.1", () => {
  const port = (server.address() as net.AddressInfo).port;
  const socket = net.connect(port, "127.0.0.1", () => {
    console.log("connected");
    process.stdin.once("data", () => {
      process.stdin.pause();
      socket.destroy(new Error("boom"));
    });
  });
  socket.on("error", (e: Error) => console.log("error", e.message));
  socket.on("close", (hadError: boolean) => {
    console.log("close", hadError);
    server.close();
  });
});
