// A refused store or delete throws in strict code and is silent in sloppy code.
// The function that holds it decides, also when a small function is called from
// a function of the other strictness.
const keys = ["a", "b"];
const frozen: Record<string, any> = Object.freeze({ a: 1 }) as any;
const attempt = (label: string, run: () => unknown) => {
  try { console.log(label, String(run())); } catch (e: any) { console.log(label, e.name + ": " + e.message); }
};
function strictNamed(o: any) { "use strict"; o.a = 2; return "end"; }
function strictNamedAdd(o: any) { "use strict"; o.a += 1; return "end"; }
function strictNamedStep(o: any) { "use strict"; o.a++; return "end"; }
function strictKeyed(o: any, k: string) { "use strict"; o[k] = 2; return "end"; }
function strictKeyedAdd(o: any, k: string) { "use strict"; o[k] += 1; return "end"; }
function strictKeyedStep(o: any, k: string) { "use strict"; o[k]++; return "end"; }
function strictKeyedOr(o: any, k: string) { "use strict"; o[k] ??= 1; return "end"; }
function strictDelete(o: any, k: string) { "use strict"; return delete o[k]; }
function strictDeleteNamed(o: any) { "use strict"; return delete o.a; }
function sloppyNamed(o: any) { o.a = 2; return "end"; }
function sloppyNamedAdd(o: any) { o.a += 1; return "end"; }
function sloppyNamedStep(o: any) { o.a++; return "end"; }
function sloppyKeyed(o: any, k: string) { o[k] = 2; return "end"; }
function sloppyKeyedAdd(o: any, k: string) { o[k] += 1; return "end"; }
function sloppyKeyedStep(o: any, k: string) { o[k]++; return "end"; }
function sloppyKeyedOr(o: any, k: string) { o[k] ??= 1; return "end"; }
function sloppyDelete(o: any, k: string) { return delete o[k]; }
function sloppyDeleteNamed(o: any) { return delete o.a; }

attempt("strict named =", () => strictNamed(frozen));
attempt("strict named +=", () => strictNamedAdd(frozen));
attempt("strict named ++", () => strictNamedStep(frozen));
attempt("strict keyed =", () => strictKeyed(frozen, keys[0]));
attempt("strict keyed +=", () => strictKeyedAdd(frozen, keys[0]));
attempt("strict keyed ++", () => strictKeyedStep(frozen, keys[0]));
attempt("strict keyed ??=", () => strictKeyedOr(frozen, keys[1]));
attempt("strict delete", () => strictDelete(frozen, keys[0]));
attempt("strict delete named", () => strictDeleteNamed(frozen));
attempt("sloppy named =", () => { "use strict"; return sloppyNamed(frozen); });
attempt("sloppy named +=", () => { "use strict"; return sloppyNamedAdd(frozen); });
attempt("sloppy named ++", () => { "use strict"; return sloppyNamedStep(frozen); });
attempt("sloppy keyed =", () => { "use strict"; return sloppyKeyed(frozen, keys[0]); });
attempt("sloppy keyed +=", () => { "use strict"; return sloppyKeyedAdd(frozen, keys[0]); });
attempt("sloppy keyed ++", () => { "use strict"; return sloppyKeyedStep(frozen, keys[0]); });
attempt("sloppy keyed ??=", () => { "use strict"; return sloppyKeyedOr(frozen, keys[1]); });
attempt("sloppy delete", () => { "use strict"; return sloppyDelete(frozen, keys[0]); });
attempt("sloppy delete named", () => { "use strict"; return sloppyDeleteNamed(frozen); });

// Called from the top level, from a loop, and as a local arrow function.
try { strictNamedAdd(frozen); console.log("top silent"); } catch (e: any) { console.log("top", e.message); }
function loop(o: any) { let n = 0; for (let i = 0; i < 3; i++) { try { strictKeyedAdd(o, keys[0]); } catch { n++; } sloppyKeyedAdd(o, keys[0]); } return n; }
attempt("loop", () => loop(frozen));
function strictLocal(o: any) { "use strict"; const set = (p: any) => (p.a = 5); return set(o); }
function mixedLocal(o: any) { const set = (p: any) => { "use strict"; return p.a = 5; }; return set(o); }
function sloppyLocal(o: any) { const set = (p: any) => (p.a = 5); return set(o); }
attempt("strict local arrow", () => strictLocal(frozen));
attempt("strict arrow in a sloppy function", () => mixedLocal(frozen));
attempt("sloppy local arrow", () => sloppyLocal(frozen));

// Class code is strict.
class Box { held: any; constructor(held: any) { this.held = held; } add(k: string) { this.held[k] += 1; return "end"; } set() { this.held.a = 2; return "end"; } }
attempt("method keyed", () => { const b = new Box(frozen); return b.add(keys[0]); });
attempt("method named", () => { const b = new Box(frozen); return b.set(); });
console.log(JSON.stringify(frozen));
