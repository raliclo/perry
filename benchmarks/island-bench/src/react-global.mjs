// Puts React on globalThis.R. twin-entry.mjs imports this module before
// app.ts, and ES modules evaluate in import order, so R exists when app.ts runs.
import * as R from "./react-entry.mjs";
globalThis.R = R;
