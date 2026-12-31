// size: 400
function main(n) {
  const rows = []; for (let i = 0; i < 1000; i++) rows.push({ id: i, name: "row " + i, tags: ["a", "b\n" + i], ok: i % 3 === 0, score: i / 8, sub: { x: null, y: [1, 2, i] } });
  let s = 0;
  for (let r = 0; r < n; r++) { rows[0].id = r; const t = JSON.stringify(rows), b = JSON.parse(t); s = (s + t.length + b[r % 1000].sub.y[2] + b[0].id) | 0; }
  return s;
}
