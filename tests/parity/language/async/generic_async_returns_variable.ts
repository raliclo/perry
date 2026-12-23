// A generic async function called with a type argument returns the variable it
// declared before its first await.
const tick = async (v: any) => v;
async function direct<T>(x: T): Promise<any> { let r: any = x; await null; return r; }
async function assigned<T>(x: T): Promise<any> { let r: any; r = x; await null; return r; }
async function counted<T>(xs: T[]): Promise<any> { let n = 0; for (const x of xs) { await tick(x); n++; } return n; }
async function called<T>(f: () => T): Promise<any> { let r: T | undefined; const w = async () => { r = f(); }; await w(); return r; }
async function mapped<T>(xs: T[]): Promise<any> { let last: any = null; await Promise.all(xs.map(async (x) => { await tick(1); last = x; })); return last; }
async function chained<T>(x: T): Promise<any> { let r: any; await tick(x).then((v) => { r = v; }); return r; }
async function caught<T>(x: T): Promise<any> { let r: any = "before"; try { await Promise.reject(x); } catch (e) { r = e; } return r; }
async function* yielded<T>(xs: T[]): AsyncGenerator<any> { let r: any = "start"; for (const x of xs) { await null; yield r; r = x; } return r; }
class Box { async held<T>(x: T): Promise<any> { let r: any = x; await null; return r; } }

const a: any = await direct<number>(5), b: any = await direct<{ a: string }>({ a: "A" }), c: any = await direct<string>("s");
console.log("direct", a ? "yes" : "no", a + 1, b ? "yes" : "no", b.a, c ? "yes" : "no", c.length);
const d: any = await assigned<number>(5), e: any = await assigned<string>("t");
console.log("assigned", d ? "yes" : "no", d, e ? "yes" : "no", e);
const f: any = await counted<number>([1, 2]), g: any = await counted<string>(["x"]);
console.log("counted", f ? "yes" : "no", f, g ? "yes" : "no", g);
const h: any = await called<number>(() => 5), i: any = await called<any>(() => ({ a: "B" }));
console.log("called", h ? "yes" : "no", h, i ? "yes" : "no", i.a);
const j: any = await mapped<{ a: string }>([{ a: "A" }, { a: "B" }]);
console.log("mapped", j ? "yes" : "no", j.a);
const k: any = await chained<number>(6);
console.log("chained", k ? "yes" : "no", k);
const l: any = await caught<string>("reason");
console.log("caught", l ? "yes" : "no", l);
const m: any = await new Box().held<number>(8);
console.log("method", m ? "yes" : "no", m);
for await (const v of yielded<number>([1, 2, 3])) console.log("yielded", v);
export {};
