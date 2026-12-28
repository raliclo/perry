// The same literals on the main thread, and one built once: neither may change.
function count(n: number): number {
  const once = /b\d/;
  let c = 0;
  for (let i = 0; i < n; i++) {
    if (/a@(\w+)/.test(i % 3 ? "xa@bc" : "zz")) c++;
    if (once.test(i % 5 ? "ab1" : "a")) c++;
  }
  return c;
}
console.log("BENCH", count(Number(process.argv[2] ?? 100000)));
