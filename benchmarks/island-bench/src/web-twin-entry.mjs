// The web twin: app-web.ts run by the JS engine, with the shims on globalThis.
// Order matters: the shims must exist before app-web.ts evaluates.
import "./web-shim.mjs";
import "../app-web.ts";
