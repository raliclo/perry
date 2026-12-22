// A defaulted parameter that a closure captures holds the default when the
// caller passes `undefined` or nothing, also when every value it ends up with
// is a Number.
function read(n = 42) {
  return () => n;
}
console.log(read()(), read(undefined)(), read(99)());

function step(n = 1) {
  const next = () => ++n;
  next();
  return next();
}
console.log(step(), step(undefined), step(10));

// The parameter shares its closure scope with a written local.
function shared(n = 7) {
  let k = 0;
  const add = () => {
    k++;
    n += 2;
    return n + k;
  };
  add();
  return add() + n;
}
console.log(shared(), shared(1), shared(undefined));

const later = (a = () => b, b = 5) => a();
console.log(later(), later(undefined, 6), later(() => 8));

class Limits {
  limit: () => number;
  constructor(points = 4, duration = 1.5) {
    this.limit = () => points * duration;
  }
  scaled(by = 3) {
    return [1, 2].map((x) => x * by);
  }
  static of(size = 2) {
    return () => size;
  }
}
console.log(new Limits().limit(), new Limits(2).limit(), new Limits(undefined, 1).limit());
console.log(new Limits().scaled(), new Limits().scaled(5), Limits.of()(), Limits.of(9)());

function bound(limit = 3) {
  let i = 0;
  return { next: () => ({ done: i++ >= limit, i }) };
}
const it = bound();
let rounds = 0;
while (!it.next().done && rounds < 10) rounds++;
console.log("rounds", rounds);
