import * as http from "node:http";
const s: any = (http.createServer as any)({ uniqueHeaders: ["A", "b"] }, () => {});
const k = Object.getOwnPropertySymbols(s).find((x) => x.description === "kUniqueHeaders")!;
console.log(s[k].size, s[k].has("a"), s[k].has("z"));
