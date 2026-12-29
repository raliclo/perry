// Never leaves the fast path of a property read: numbers, strings and arrays of known shape.
const N = Number(process.argv[3] ?? 200);
let h = 0;
for (let r = 0; r < N; r++) {
  const rows: { id: number; name: string }[] = [];
  for (let i = 0; i < 50; i++) rows.push({ id: i, name: "item " + i });
  for (const row of rows) h = (h * 31 + row.id + row.name.length) | 0;
  h = (h + JSON.stringify(rows).length) | 0;
}
console.log(process.argv[2], h);
