// Members of a required node:inspector/promises that are kept in variables.
import { createRequire } from "node:module";

const inspector = createRequire(import.meta.url)("node:inspector/promises");
const url = inspector.url;
const network = inspector.Network;
const { close, open, waitForDebugger } = inspector;
const members = { url, network, close, open, waitForDebugger, console: inspector.console };
for (const [name, value] of Object.entries(members)) console.log(name, value ? "yes" : "no");
console.log(url ? "has url" : "no url", network ? "has Network" : "no Network", close ? 1 : 0);
