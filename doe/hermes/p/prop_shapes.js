// size: 24000000
function main(n) {
  const os = [{ v: 1 }, { a: 1, v: 2 }, { a: 1, b: 1, v: 3 }, { b: 1, v: 4 }, { c: 1, v: 5 }, { c: 1, d: 1, v: 6 }, { d: 1, v: 7 }, { e: 1, v: 8 },
    { f: 1, v: 9 }, { g: 1, v: 10 }, { h: 1, v: 11 }, { i: 1, v: 12 }, { j: 1, v: 13 }, { k: 1, v: 14 }, { l: 1, v: 15 }, { m: 1, v: 16 }];
  let s = 0;
  for (let i = 0; i < n; i++) s = (s + os[i & 15].v) | 0;
  return s;
}
