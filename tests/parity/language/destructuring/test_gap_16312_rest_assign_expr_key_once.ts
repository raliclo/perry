// #16312 follow-up: a value-used object-rest assignment whose pattern suspends
// (an `await` or `yield` in it) evaluates each computed key once. A key with
// side effects runs once, and a getter that changes what the key expression
// reads does not change what the rest excludes. The statement form, which
// already evaluated each key once, runs beside it as the reference.
const log: string[] = [];
const keyObj = { toString() { log.push("toString"); return "a"; } };
const key = () => { log.push("key"); return keyObj; };
const src = { get a() { log.push("get a"); return 1; }, b: 2, c: 3 };
const sym = Symbol("s");
const symKey = () => { log.push("symKey"); return sym; };
const symSrc = { get [sym]() { log.push("get sym"); return 4; }, d: 5, [Symbol.for("t")]: 6 };
const show = (tag: string, ...rest: any[]) => {
  console.log(tag, log.join(","), ...rest);
  log.length = 0;
};

async function awaitForms() {
  let a: any, c: any, r: any;
  const v1 = ({ [await key()]: a, ...r } = src);
  show("await value", a, JSON.stringify(r), v1 === src);
  ({ [await key()]: a, ...r } = src);
  show("await stmt", a, JSON.stringify(r));
  // The counting key comes before the suspension.
  const v2 = ({ [key()]: a, [await "c"]: c, ...r } = src);
  show("await before value", a, c, JSON.stringify(r), v2 === src);
  ({ [key()]: a, [await "c"]: c, ...r } = src);
  show("await before stmt", a, c, JSON.stringify(r));
  // The getter for the first key changes the variable that key reads.
  let kv = "x";
  const moving = { get x() { kv = "y"; return 1; }, y: 2, z: 3 };
  const v3 = ({ [kv]: a, [await "z"]: c, ...r } = moving);
  console.log("moving value", kv, a, c, JSON.stringify(r), v3 === moving);
  kv = "x";
  ({ [kv]: a, [await "z"]: c, ...r } = moving);
  console.log("moving stmt", kv, a, c, JSON.stringify(r));
  // Symbol keys.
  const v4 = ({ [await symKey()]: a, ...r } = symSrc);
  show("symbol value", a, JSON.stringify(r), Object.getOwnPropertySymbols(r).length, v4 === symSrc);
  ({ [await symKey()]: a, ...r } = symSrc);
  show("symbol stmt", a, JSON.stringify(r), Object.getOwnPropertySymbols(r).length);
  // Nested pattern.
  const outer = { inner: src };
  const v5 = ({ inner: { [await key()]: a, ...r } } = outer);
  show("nested value", a, JSON.stringify(r), v5 === outer);
  ({ inner: { [await key()]: a, ...r } } = outer);
  show("nested stmt", a, JSON.stringify(r));
}

function* yieldForms(): Generator<any, void, any> {
  let a: any, c: any, r: any;
  const v1 = ({ [yield "k"]: a, ...r } = src);
  show("yield value", a, JSON.stringify(r), v1 === src);
  ({ [yield "k"]: a, ...r } = src);
  show("yield stmt", a, JSON.stringify(r));
  let kv = "x";
  const moving = { get x() { kv = "y"; return 1; }, y: 2, z: 3 };
  const v2 = ({ [kv]: a, [yield "k"]: c, ...r } = moving);
  console.log("yield moving value", kv, a, c, JSON.stringify(r), v2 === moving);
}

awaitForms().then(() => {
  const g = yieldForms();
  g.next();
  g.next(key());
  g.next(key());
  g.next("z");
});
