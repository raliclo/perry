// A class in a `catch` block holds the clause's parameter, not its value: it sees a later write, and
// its own writes reach the clause. Each run of the clause has its own parameter.
function later() { try { throw 5; } catch (e: any) { class B { m() { return e; } } const b = new B(); e = 6; return b.m(); } }
function own() { try { throw 5; } catch (e: any) { class B { up() { e++; } } new B().up(); return e; } }
function expression() { try { throw 5; } catch (e: any) { const K = class { m() { return e; } }; const b = new K(); e = 6; return b.m(); } }
function field() { try { throw 5; } catch (e: any) { class B { up = () => ++e; } const b = new B(); b.up(); return [b.up(), e].join(); } }
function loop() { const all: any[] = []; for (let i = 0; i < 3; i++) { try { throw i; } catch (e: any) { class B { m() { return e; } } all.push(new B()); e = e * 10; } } return all.map((b) => b.m()).join(); }
function nested() { try { throw 1; } catch (e: any) { try { throw 2; } catch (f: any) { class B { m() { return e + f; } } const b = new B(); e = 10; f = 20; return b.m(); } } }
function closure() { return [1, 2].map((v) => { try { throw v; } catch (e: any) { class B { m() { return e; } } const b = new B(); e += 10; return b.m(); } }).join(); }
function redeclared() { try { throw 5; } catch (e: any) { class B { m() { return e; } } const b = new B(); var e: any = 7; return b.m(); } }
function* generator(): any { try { throw 5; } catch (e: any) { class B { m() { return e; } } const b = new B(); e = yield e; yield b.m(); } }
async function awaited() { try { throw 5; } catch (e: any) { class B { m() { return e; } } const b = new B(); await null; e = 6; return b.m(); } }
function unchanged() { try { throw 5; } catch (e: any) { class B { m() { return e; } } return new B().m(); } }
console.log(later(), own(), expression(), field(), loop(), nested(), closure(), redeclared(), unchanged());
const it = generator();
console.log(it.next().value, it.next(8).value);
awaited().then((r) => console.log(r));
