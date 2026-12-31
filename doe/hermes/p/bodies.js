// size: 1500000
class Body {
  constructor(x, y, vx, vy, m) { this.x = x; this.y = y; this.vx = vx; this.vy = vy; this.m = m; }
}
function step(bs, dt) {
  for (let i = 0; i < bs.length; i++) {
    const a = bs[i];
    for (let j = i + 1; j < bs.length; j++) {
      const b = bs[j];
      const dx = a.x - b.x, dy = a.y - b.y, d2 = dx * dx + dy * dy + 0.01, k = dt / (d2 * Math.sqrt(d2));
      a.vx -= dx * b.m * k; a.vy -= dy * b.m * k; b.vx += dx * a.m * k; b.vy += dy * a.m * k;
    }
  }
  for (let i = 0; i < bs.length; i++) { const b = bs[i]; b.x += dt * b.vx; b.y += dt * b.vy; }
}
function main(n) {
  const bs = [new Body(0, 0, 0, 0, 10), new Body(1, 0, 0, 3, 0.1), new Body(0, 2, 2, 0, 0.2), new Body(-3, 0, 0, -1.5, 0.05)];
  for (let i = 0; i < n; i++) step(bs, 0.001);
  return bs[1].x + bs[2].y;
}
