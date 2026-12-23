// `for await` over the response of an http and an https client request, however
// the program names its type and wherever it gets the response from.
import { once } from "node:events";
import { readFileSync } from "node:fs";
import http from "node:http";
import https from "node:https";

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const answer = async (request: http.IncomingMessage, response: http.ServerResponse) => {
  if (request.url === "/fails") {
    response.writeHead(200, { "Content-Length": "100" });
    response.write("part");
    await wait(10);
    return response.destroy();
  }
  if (request.url === "/empty") return response.end();
  if (request.url === "/whole") return response.end("abc");
  for (const part of ["one ", "two ", "é three"]) {
    response.write(part);
    await wait(4);
  }
  response.end();
};
const plain = http.createServer(answer);
await new Promise<void>((resolve) => plain.listen(0, "127.0.0.1", resolve));
const url = (path = "/") => `http://127.0.0.1:${(plain.address() as any).port}${path}`;
const respond = (path = "/") =>
  new Promise<http.IncomingMessage>((resolve) => http.get(url(path), resolve));

const attempt = async (label: string, call: () => Promise<unknown>) => {
  try {
    console.log(label, await call());
  } catch (error: any) {
    console.log(label, "rejected", error.name, error.code, error.message);
  }
};

await attempt("typed, in the callback", () => new Promise((resolve, reject) => {
  http.get(url(), async (response: http.IncomingMessage) => {
    let text = "";
    try {
      for await (const chunk of response) text += chunk;
      resolve(text);
    } catch (error) {
      reject(error);
    }
  });
}));
await attempt("inferred, in the callback", () => new Promise((resolve, reject) => {
  http.get(url(), async (response) => {
    let text = "";
    try {
      for await (const chunk of response) text += chunk;
      resolve(text);
    } catch (error) {
      reject(error);
    }
  });
}));
await attempt("any, in the callback", () => new Promise((resolve, reject) => {
  http.get(url(), async (response: any) => {
    let text = "";
    try {
      for await (const chunk of response) text += chunk;
      resolve(text);
    } catch (error) {
      reject(error);
    }
  });
}));
await attempt("after once()", async () => {
  const request = http.request(url());
  request.end();
  const [response] = await once(request, "response");
  let text = "";
  for await (const chunk of response) text += chunk;
  return text;
});
await attempt("from a promise", async () => {
  const response = await respond();
  let text = "";
  for await (const chunk of response) text += chunk;
  return text;
});
const collect = async (source: AsyncIterable<Buffer>) => {
  const parts: Buffer[] = [];
  for await (const chunk of source) parts.push(chunk);
  return Buffer.concat(parts).toString();
};
await attempt("in a function", async () => collect(await respond()));
await attempt("without a body", async () => (await collect(await respond("/empty"))).length);
await attempt("setEncoding()", async () => {
  const response = await respond();
  response.setEncoding("utf8");
  const kinds = new Set<string>();
  for await (const chunk of response) kinds.add(typeof chunk);
  return [...kinds].join();
});
await attempt("break", async () => {
  const response = await respond();
  let chunks = 0;
  for await (const _ of response) {
    chunks++;
    break;
  }
  return chunks;
});
await attempt("the connection drops", async () => {
  let text = "";
  try {
    for await (const chunk of await respond("/fails")) text += chunk;
  } catch (error: any) {
    return `${text}, then ${error.code} ${error.message}`;
  }
  return text;
});
// A response that is over before the loop begins emits nothing more.
const settled = (source: AsyncIterable<Buffer>) => {
  const late = wait(3000).then(() => "never settles");
  const outcome = collect(source).then(
    (text) => `ends: ${text}`,
    (error) => `throws ${error.code} ${error.message}`,
  );
  return Promise.race([outcome, late]);
};
await attempt("dropped before the loop", async () => {
  const response = await respond("/fails");
  await new Promise((resolve) => response.on("close", resolve));
  return `${(response.errored as any)?.code}, ${await settled(response)}`;
});
await attempt("destroyed before the loop", async () => {
  const response = await respond();
  response.destroy();
  await new Promise((resolve) => response.on("close", resolve));
  return `${response.errored}, ${await settled(response)}`;
});
await attempt("destroyed with an error", async () => {
  const response = await respond();
  response.on("error", () => {});
  response.req.on("error", () => {});
  response.destroy(Object.assign(new Error("own"), { code: "EOWN" }));
  await new Promise((resolve) => response.on("close", resolve));
  return settled(response);
});
await attempt("destroyed in the same turn", async () => {
  const response = await respond();
  response.destroy();
  return settled(response);
});
await attempt("again after break", async () => {
  const response = await respond();
  for await (const _ of response) break;
  return `${await settled(response)}; ${await settled(response)}`;
});
await attempt("again after break from a whole response", async () => {
  const outcomes: string[] = [];
  for (const late of [false, true]) {
    const response = await respond("/whole");
    for await (const _ of response) break;
    if (late) await wait(10);
    outcomes.push(`${await settled(response)}, ${response.errored}`);
  }
  return outcomes.join("; ");
});
await attempt("again after the end", async () => {
  const response = await respond();
  return `${await settled(response)}; ${await settled(response)}; ${response.errored}`;
});
await attempt("by hand", async () => {
  const response = await respond();
  const iterator = response[Symbol.asyncIterator]();
  const first = await iterator.next();
  const method = (response as any)[Symbol.asyncIterator];
  const other = await respond("/empty");
  const same = method === response[Symbol.asyncIterator] && method === other[Symbol.asyncIterator];
  response.destroy();
  return `${typeof method} ${same} ${first.done} ${first.value}`;
});

const read = (name: string) =>
  readFileSync(new URL(`../../tls/fixtures/${name}.pem`, import.meta.url));
const secure = https.createServer(
  { key: read("localhost-key"), cert: read("localhost-cert") },
  answer,
);
await new Promise<void>((resolve) => secure.listen(0, "127.0.0.1", () => resolve()));
await attempt("https", async () => {
  const options = {
    host: "127.0.0.1",
    port: (secure.address() as any).port,
    rejectUnauthorized: false,
  };
  const response = await new Promise<http.IncomingMessage>((resolve) => https.get(options, resolve));
  let text = "";
  for await (const chunk of response) text += chunk;
  return text;
});
process.exit(0);
