// #13556 (test262 S13_A17_T1/T2): a module-level `var` holds `undefined` until
// its declarator runs, so calling a `var`-bound function expression before its
// assignment throws a TypeError instead of reaching the later closure. Only the
// error type is printed: the message names the callee differently per engine.
try {
  var r = f();
  console.log("no throw", r);
} catch (e) {
  console.log("early call:", e instanceof TypeError, (e as Error).name);
}
console.log("before declarator:", typeof f, typeof g);
var f = function () {
  return "ONE";
};
console.log(f());

// The same through a function declared earlier that reads the binding.
function callG() {
  try {
    return g();
  } catch (e) {
    return (e instanceof TypeError) + " " + (e as Error).name;
  }
}
console.log("via function:", callG());
var g = function () {
  return "TWO";
};
console.log("after declarator:", callG());
