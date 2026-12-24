// A computed key that awaits or yields runs once for each evaluation of the class, after the heritage
// and between the keys around it.
const log: string[] = [];
const now = (n: string) => { log.push(n); return n; };
const soon = async (n: string) => { log.push(n); return n; };
class P { p() { return "p"; } }
const names = (c: any) => Object.getOwnPropertyNames(c.prototype).join();
async function order() { class A { [now("a")]() {} [await soon("b")]() {} [now("c")]() {} get [await soon("d")]() { return 1; } static [now("e")]() { return "static"; } } return names(A) + " " + (A as any).e(); }
async function heritage() { const parent = () => { now("parent"); return P; }; class A extends parent() { [await soon("x")]() { return this.p(); } } return (new A() as any).x(); }
async function statics() { class A { static n = now("init"); [await soon("y")]() { return A.n; } } return (new A() as any).y(); }
async function expression() { const A = class { [await soon("z")]() {} }; return names(A); }
async function field() { class A { [await soon("f")] = 1; [now("g")]() {} } return Object.keys(new A()).join() + " " + names(A); }
async function captured() { const v = now("v"); class A { [await soon("k")]() { return v; } } return (new A() as any).k(); }
async function objectKey() { class A { [await ({ toString: () => now("t") } as any)]() {} [now("u")]() {} } return names(A); }
function* generator(): any { class A { [yield 1]() {} static [yield 2]() {} } return names(A) + " " + Object.getOwnPropertyNames(A).filter((n) => n === "s"); }
(async () => {
  for (const f of [order, heritage, statics, expression, field, captured, objectKey]) for (let i = 0; i < 2; i++) { log.length = 0; const r = await f(); console.log(f.name, r, "|", log.join(" ")); }
  for (let i = 0; i < 2; i++) { const it = generator(); console.log(it.next().value, it.next("m").value, it.next("s").value); }
})();
