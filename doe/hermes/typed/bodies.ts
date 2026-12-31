// size: 1500000
class Body {
  x: number; y: number; vx: number; vy: number; m: number;
  constructor(x: number, y: number, vx: number, vy: number, m: number) { this.x = x; this.y = y; this.vx = vx; this.vy = vy; this.m = m; }
}
function step(bs: Body[], dt: number): void {
  for (let i: number = 0; i < bs.length; i++) {
    const a: Body = bs[i];
    for (let j: number = i + 1; j < bs.length; j++) {
      const b: Body = bs[j];
      const dx: number = a.x - b.x, dy: number = a.y - b.y, d2: number = dx * dx + dy * dy + 0.01, k: number = dt / (d2 * Math.sqrt(d2));
      a.vx -= dx * b.m * k; a.vy -= dy * b.m * k; b.vx += dx * a.m * k; b.vy += dy * a.m * k;
    }
  }
  for (let i: number = 0; i < bs.length; i++) { const b: Body = bs[i]; b.x += dt * b.vx; b.y += dt * b.vy; }
}
function main(n: number): number {
  const bs: Body[] = [new Body(0, 0, 0, 0, 10), new Body(1, 0, 0, 3, 0.1), new Body(0, 2, 2, 0, 0.2), new Body(-3, 0, 0, -1.5, 0.05)];
  for (let i: number = 0; i < n; i++) step(bs, 0.001);
  return bs[1].x + bs[2].y;
}
