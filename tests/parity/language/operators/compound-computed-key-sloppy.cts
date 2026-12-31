// A refused store in sloppy code is silent; the value of the expression stays.
const keys = ["a", "b"];
function attempt(label: string, run: () => unknown) {
  try { console.log(label, JSON.stringify(run())); } catch (e: any) { console.log(label, e.name + ": " + e.message); }
}
const frozen: Record<string, number> = Object.freeze({ a: 1 }) as any;
attempt("frozen +=", () => frozen[keys[0]] += 1);
attempt("frozen statement", () => { frozen[keys[0]] += 1; frozen[keys[0]]++; frozen[keys[1]] ??= 1; return frozen; });
const table: Record<number, number> = Object.freeze({ 3: 1 }) as any;
attempt("frozen number key", () => { for (const n of [3, 4]) { table[n] += 1; table[n + 0]++; } return table; });
const sealed: Record<string, number> = Object.seal({ a: 1 }) as any;
attempt("sealed", () => { sealed[keys[0]] += 1; sealed[keys[1]] += 1; return sealed; });
const base: Record<string, number> = Object.defineProperty({} as any, "a", { value: 1 });
attempt("inherited read-only", () => { const o: Record<string, number> = Object.create(base); o[keys[0]] += 1; return Object.keys(o); });
attempt("getter only", () => { const o: Record<string, number> = { get a() { return 4; } } as any; o[keys[0]] += 1; o[keys[0]]--; return o; });
attempt("right side freezes", () => { const o: Record<string, any> = { a: 1 }; o[keys[0]] += (Object.freeze(o), 1); return o; });
attempt("string base", () => { const t: { [k: string]: any } = "abc" as any; t[keys[0]] += 1; return t; });
attempt("number base", () => { const t: { [k: string]: any } = 5 as any; t[keys[0]] ??= 1; return t; });
attempt("for-of target", () => { for (frozen[keys[0]] of [7]); return frozen; });
