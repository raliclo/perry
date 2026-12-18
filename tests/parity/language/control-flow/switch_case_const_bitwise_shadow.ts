// #17232: a `const` declared in one switch case and used as a bitwise
// operand in a later case. Entering at the later case reads it in its dead
// zone, which throws; falling through from its own case reads the value.
function f(k: number, a: number[]) {
  let h = 0;
  switch (k) {
    case 0: const v = a[0];
    case 1: h = (v | 0) + (v & 7);
  }
  return h;
}
function g(a: Float64Array) { const v = a[0]; return (v & 7) + (v | 0); }
console.log(f(0, [13]), f(0, []));
try { console.log(f(1, [13])); } catch (e) { console.log((e as Error).name); }
const fa = new Float64Array(1);
fa[0] = 13.5;
console.log(g(fa), g(new Float64Array(0)));
