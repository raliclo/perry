// #15155: a construct-only function's `this` is not the global object, but a
// "constructor" key assembled at run time still reaches the function itself,
// and a detached call of it has the global object as `this`.
function E(this: any) {
  return this;
}
const f = (new (E as any)())["constr" + "uctor"];
console.log(f === E);
console.log(typeof f()["htaM".split("").reverse().join("")].abs);
