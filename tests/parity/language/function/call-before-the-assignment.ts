// A call of a variable that holds no function yet names the variable.
const report = (e: any) => console.log(e instanceof TypeError, String(e));
try { f(); } catch (e) { report(e); }
var f = function () { return "f"; };
try { g(1, 2); } catch (e) { report(e); }
var g = (a: number, b: number) => a + b;
try { rest(1, 2, 3); } catch (e) { report(e); }
var rest = (...all: number[]) => all.length;
try { recursive(2); } catch (e) { report(e); }
var recursive = function (n: number): number { return n ? recursive(n - 1) : 0; };
try { captured(); } catch (e) { report(e); }
var captured = function (): any { return captured; };
try { wide(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17); } catch (e) { report(e); }
var wide = (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number,
  j: number, k: number, l: number, m: number, n: number, o: number, p: number, q: number) => a + q;
try { outer(inner()); } catch (e) { report(e); }
var inner = () => 1;
try { outer(inner()); } catch (e) { report(e); }
var outer = (n: number) => n;

let typed: () => void = undefined as any;
try { typed(); } catch (e) { report(e); }
function parameter(callback: () => void) { callback(); }
try { parameter(undefined as any); } catch (e) { report(e); }
try { parameter(3 as any); } catch (e) { report(e); }

console.log(f(), g(1, 2), rest(1, 2, 3), recursive(3), captured() === captured, outer(inner()),
  wide(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17));
