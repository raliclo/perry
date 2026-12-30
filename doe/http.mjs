// A plain node:http server that ends after argv[2] requests.
import { createServer } from "node:http";
let left = Number(process.argv[2]);
const server = createServer((req, res) => {
  res.end("ok " + req.url);
  if (--left === 0) { res.on("finish", () => { server.close(); server.closeAllConnections(); }); }
});
server.listen(0, "127.0.0.1", () => console.log(server.address().port));
