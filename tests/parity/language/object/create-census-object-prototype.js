"use strict";
// An unrelated freeze resolves to its target; one that reaches
// Object.prototype through a parameter still intercepts a literal's adds.
const COLORS = Object.freeze({ red: 1 });
const build = (n) => {
  const o = {};
  o.kept = n;
  o.toString = n;
  return Object.keys(o).length;
};
const freeze = (target) => Object.freeze(target);
console.log(COLORS.red, build(1));
freeze(Object.prototype);
try {
  console.log(build(2));
} catch (e) {
  console.log(e.constructor.name);
}
