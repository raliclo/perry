// A function whose last return is a whole-number literal returns an integer
// only if every return does, including the ones nested in loops, try, switch
// and labeled statements. Each result is stored in a local before printing,
// since the i32 slot is what a wrongly integer-typed call fills (#16811).

function forLoop(a: number): number {
  for (let i = 0; i < 2; i = i + 1) {
    if (a > 0.1) { return 0.25; }
  }
  return 1.0;
}

function whileLoop(a: number): number {
  let i = 0;
  while (i < 3) {
    if (a > 0.1) return 0.5;
    i = i + 1;
  }
  return 1;
}

function doWhile(a: number): number {
  do {
    if (a > 0.1) return -1.75;
  } while (a < 0);
  return 2;
}

function nested(a: number): number {
  for (let i = 0; i < 2; i++) {
    for (let j = 0; j < 2; j++) {
      if (i + j + a > 1.5) return i + j + 0.125;
    }
  }
  return 3;
}

function labeled(a: number): number {
  outer: for (let i = 0; i < 2; i++) {
    for (let j = 0; j < 2; j++) {
      if (a < 0) break outer;
      if (j > 0) return 0.75;
    }
  }
  return 4;
}

function viaSwitch(a: number): number {
  switch (a) {
    case 1: return 1.5;
    case 2: return 2;
  }
  return 0;
}

function viaTry(a: number): number {
  try {
    if (a > 0) return a / 4;
  } catch (e) {
    return 6;
  }
  return 5;
}

function viaCatch(a: number): number {
  try {
    if (a > 0) throw new Error("x");
  } catch (e) {
    return 0.0625;
  }
  return 7;
}

function viaFinally(a: number): number {
  try {
    a = a + 1;
  } finally {
    if (a > 1) return 8.5;
  }
  return 8;
}

// All-integer returns at every depth: still integers.
function allWhole(a: number): number {
  for (let i = 0; i < 2; i++) {
    if (a > i) return (a * 3) | 0;
  }
  return 9;
}

const r1 = forLoop(1.0);
const r1w = forLoop(0);
const r2 = whileLoop(1);
const r3 = doWhile(1);
const r4 = nested(1);
const r5 = labeled(1);
const r5w = labeled(-1);
const r6 = viaSwitch(1);
const r6w = viaSwitch(2);
const r7 = viaTry(1);
const r8 = viaCatch(1);
const r9 = viaFinally(1);
const r10 = allWhole(1.5);
const r10w = allWhole(-1);
console.log(r1, r1w, r2, r3, r4, r5, r5w);
console.log(r6, r6w, r7, r8, r9, r10, r10w);

let acc = 0;
for (let k = 0; k < 4; k++) {
  const v = forLoop(k);
  acc = acc + v;
}
console.log("acc", acc);
console.log("inline", forLoop(1.0) + 0.0, "" + nested(1));
