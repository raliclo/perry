// #13556: calling a `var`-bound function expression before its assignment
// throws a TypeError (the binding is still undefined). Only the error type is
// compared; the message text differs between engines.
try {
  var r = f();
  console.log("no throw", r);
} catch (e) {
  console.log(e instanceof TypeError, (e as Error).name);
}
var f = function () {
  return "ONE";
};
console.log(f());
