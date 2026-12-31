// The Set of a server's `uniqueHeaders` comes from the runtime: the program
// need not name `Set` to read its members.
import * as http from "node:http";

const server: any = (http.createServer as any)({ uniqueHeaders: ["A", "b"] }, () => {});
const key = Object.getOwnPropertySymbols(server).find((k) => k.description === "kUniqueHeaders")!;
const headers = server[key];
console.log(headers.size, headers.has("a"), headers.has("A"));
console.log(headers.missing, "size" in headers, typeof headers.forEach);
for (let i = 0; i < 100; i++) if (headers.size !== 2 || !headers.has("b")) console.log("differs", i);
