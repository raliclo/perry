// size: 40
function main(n) {
  let s = 0;
  for (let r = 0; r < n; r++) {
    const m = 400000, u = new Uint8Array(m), f = new Float64Array(m);
    for (let i = 2; i * i < m; i++) if (u[i] === 0) for (let j = i * i; j < m; j += i) u[j] = 1;
    for (let i = 0; i < m; i++) f[i] = u[i] * 0.5 + i;
    for (let i = 0; i < m; i++) s = (s + f[i] * 2) % 1000003;
  }
  return s;
}
