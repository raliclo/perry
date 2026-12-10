// #14976 (enumerate phase): `for (const k in o)` over a plain object with no
// enumerable inherited keys visits exactly the keys `Object.keys(o)` returns,
// so it should cost no more than looping over that array, which also has to
// allocate the array. The check runs both loops over the same objects (12
// shape families, 6-11 keys each) with the same body and compares their times,
// which is independent of machine speed. Node runs for-in at about a third of
// the cost of the Object.keys loop; the limit is 1.2 times. Timings are the
// minimum of three repeats, and only the verdict is printed on success, so the
// output is the same on Node and Perry.

const FIELDS = ["id", "threadId", "role", "text", "createdAt", "updatedAt", "status", "model", "turnId", "seq",
  "parentId", "attachments", "tokens", "approval", "error", "branch"];

function makeObjects(n: number): any[] {
  const out: any[] = [];
  for (let i = 0; i < n; i++) {
    const o: any = { kind: "k" + (i % 12) };
    const fam = i % 12;
    for (let f = 0; f < 6 + (fam % 6); f++) o[FIELDS[(f * (fam + 1) + fam) % FIELDS.length]] = f;
    out.push(o);
  }
  return out;
}

function viaForIn(objs: any[], rounds: number): number {
  let total = 0;
  for (let r = 0; r < rounds; r++) {
    for (let i = 0; i < objs.length; i++) {
      for (const k in objs[i]) total += k.length;
    }
  }
  return total;
}

function viaKeys(objs: any[], rounds: number): number {
  let total = 0;
  for (let r = 0; r < rounds; r++) {
    for (let i = 0; i < objs.length; i++) {
      for (const k of Object.keys(objs[i])) total += k.length;
    }
  }
  return total;
}

function timed(f: () => void): number {
  const t0 = performance.now();
  f();
  return performance.now() - t0;
}

const objs = makeObjects(2000);
const ROUNDS = 100;
const LIMIT = 1.2;
let a = viaForIn(objs, 5);
let b = viaKeys(objs, 5); // warm-up
let forInMs = Infinity;
let keysMs = Infinity;
for (let rep = 0; rep < 3; rep++) {
  forInMs = Math.min(forInMs, timed(() => { a = viaForIn(objs, ROUNDS); }));
  keysMs = Math.min(keysMs, timed(() => { b = viaKeys(objs, ROUNDS); }));
}

console.log("for-in total", a, "Object.keys total", b, "same", a === b);
const ratio = forInMs / Math.max(keysMs, 0.5);
if (ratio <= LIMIT) {
  console.log("enumerate: for-in costs no more than an Object.keys loop");
} else {
  console.log(
    "enumerate: for-in took " + forInMs.toFixed(1) + " ms, the Object.keys loop " + keysMs.toFixed(1) +
      " ms (ratio " + ratio.toFixed(2) + ", limit " + LIMIT + ")",
  );
}
