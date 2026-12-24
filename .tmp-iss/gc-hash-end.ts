import { createHash } from "node:crypto";
const hash = createHash("sha256");
hash.on("data", (data) => console.log(data.toString("hex")));
hash.end("6b65");
