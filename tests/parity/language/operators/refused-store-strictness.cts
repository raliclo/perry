// A refused store or delete throws in strict code and is silent in sloppy code.
// The function that holds it decides, also when a small function is called from
// a function of the other strictness.
const keys = ["a", "b"];
const frozen: Record<string, any> = Object.freeze({ a: 1 }) as any;
const attempt = (label: string, run: () => unknown, words = true) => {
  try { console.log(label, String(run())); } catch (e: any) { console.log(label, words ? e.name + ": " + e.message : e.name); }
};
function strictNamed(o: any) { "use strict"; o.a = 2; }
function strictNamedAdd(o: any) { "use strict"; o.a += 1; }
function strictNamedStep(o: any) { "use strict"; o.a++; }
function strictKeyed(o: any, k: string) { "use strict"; o[k] = 2; }
function strictKeyedAdd(o: any, k: string) { "use strict"; o[k] += 1; }
function strictKeyedStep(o: any, k: string) { "use strict"; o[k]++; }
function strictKeyedOr(o: any, k: string) { "use strict"; o[k] ??= 1; }
function strictDelete(o: any, k: string) { "use strict"; return delete o[k]; }
function strictDeleteNamed(o: any) { "use strict"; return delete o.a; }
function sloppyNamed(o: any) { o.a = 2; }
function sloppyNamedAdd(o: any) { o.a += 1; }
function sloppyNamedStep(o: any) { o.a++; }
function sloppyKeyed(o: any, k: string) { o[k] = 2; }
function sloppyKeyedAdd(o: any, k: string) { o[k] += 1; }
function sloppyKeyedStep(o: any, k: string) { o[k]++; }
function sloppyKeyedOr(o: any, k: string) { o[k] ??= 1; }
function sloppyDelete(o: any, k: string) { return delete o[k]; }
function sloppyDeleteNamed(o: any) { return delete o.a; }

attempt("strict named =", () => { strictNamed(frozen); return "end"; });
attempt("strict named +=", () => { strictNamedAdd(frozen); return "end"; });
attempt("strict named ++", () => { strictNamedStep(frozen); return "end"; });
attempt("strict keyed =", () => { strictKeyed(frozen, keys[0]); return "end"; });
attempt("strict keyed +=", () => { strictKeyedAdd(frozen, keys[0]); return "end"; });
attempt("strict keyed ++", () => { strictKeyedStep(frozen, keys[0]); return "end"; });
attempt("strict keyed ??=", () => { strictKeyedOr(frozen, keys[1]); return "end"; });
attempt("strict delete", () => strictDelete(frozen, keys[0]), false);
attempt("strict delete named", () => strictDeleteNamed(frozen), false);
attempt("sloppy named =", () => { "use strict"; sloppyNamed(frozen); return "end"; });
attempt("sloppy named +=", () => { "use strict"; sloppyNamedAdd(frozen); return "end"; });
attempt("sloppy named ++", () => { "use strict"; sloppyNamedStep(frozen); return "end"; });
attempt("sloppy keyed =", () => { "use strict"; sloppyKeyed(frozen, keys[0]); return "end"; });
attempt("sloppy keyed +=", () => { "use strict"; sloppyKeyedAdd(frozen, keys[0]); return "end"; });
attempt("sloppy keyed ++", () => { "use strict"; sloppyKeyedStep(frozen, keys[0]); return "end"; });
attempt("sloppy keyed ??=", () => { "use strict"; sloppyKeyedOr(frozen, keys[1]); return "end"; });
attempt("sloppy delete", () => { "use strict"; return sloppyDelete(frozen, keys[0]); }, false);
attempt("sloppy delete named", () => { "use strict"; return sloppyDeleteNamed(frozen); }, false);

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
