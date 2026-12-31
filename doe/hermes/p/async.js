// size: 1500000
async function add(a, b) { return a + b; }
async function main(n) {
  let s = 0; for (let i = 0; i < n; i++) s = (await add(s, i)) | 0;
  const all = await Promise.all([1, 2, 3].map((x) => add(x, s)));
  return s + ":" + all.length;
}
