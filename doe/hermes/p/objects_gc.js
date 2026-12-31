// size: 10000000
function main(n) {
  const ring = new Array(1000).fill(null); let s = 0;
  for (let i = 0; i < n; i++) { const o = { id: i, pos: { x: i, y: i + 1 }, tag: [i, i + 1] }; ring[i % 1000] = o; s = (s + o.pos.y + ring[(i * 7) % 1000 <= i ? (i * 7) % 1000 : 0].tag[0]) | 0; }
  return s;
}
