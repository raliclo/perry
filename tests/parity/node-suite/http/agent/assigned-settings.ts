// #17838: an Agent's settings read back as they were assigned, an own property
// that holds `undefined` is present, and a wrong agent is named in the error.
import http from "node:http";

const settings = ["maxSockets", "maxFreeSockets", "maxTotalSockets", "keepAliveMsecs", "totalSocketCount"];
for (const name of settings) {
  const agent: any = new http.Agent();
  for (const value of [null, undefined, "2", true, -1, NaN, 7] as any[]) {
    agent[name] = value;
    console.log(name, typeof agent[name], agent[name]);
  }
  const object = { limit: 1 };
  agent[name] = object;
  console.log(name, agent[name] === object);
}
const typed = new http.Agent();
(typed as any).maxSockets = null;
console.log(typed.maxSockets);

const agent: any = new http.Agent();
agent.note = 1;
agent.empty = undefined;
console.log("note" in agent, "empty" in agent, "missing" in agent, Reflect.has(agent, "empty"));
delete agent.empty;
console.log("empty" in agent);

class Pool {}
for (const value of [{}, 5, "x", true, [], new Pool(), function named() {}] as any[]) {
  try {
    http.get({ host: "127.0.0.1", port: 1, agent: value });
  } catch (error: any) {
    console.log(error.name, error.code, error.message);
  }
}

// The limits still count: "1" allows one connection at a time.
let connections = 0;
const server = http.createServer((_request, response) => setTimeout(() => response.end("ok"), 20));
server.on("connection", () => connections++);
await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
const { port } = server.address() as any;
const get = (pool: http.Agent) =>
  new Promise<void>((done) => {
    http.get({ host: "127.0.0.1", port, agent: pool }, (response) => response.resume().on("end", done));
  });
for (const limit of ["1", 1, "2", 2] as any[]) {
  const pool: any = new http.Agent({ keepAlive: true });
  pool.maxSockets = limit;
  connections = 0;
  await Promise.all([1, 2, 3, 4].map(() => get(pool)));
  console.log("limit", typeof limit, limit, "connections", connections);
  pool.destroy();
}
server.close();
