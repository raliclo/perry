// Reconstructed: the comment of 2026-10-23 (0, 1 and 18 groups) without its patterns; the control reads the same lines.
const variant = process.argv[2]; const N = Number(process.argv[3]);
const R: Record<string, RegExp> = {
  g18: /^(\s*)(?:(export)\s+)?([\w.-]+)(\s*)=(\s*)(?:(')([^']*)(')|(")([^"]*)(")|(`)([^`]*)(`)|([^#\r\n]*))(\s*)(?:#(.*))?$/,
  g1: /^\s*(?:export\s+)?([\w.-]+)\s*=\s*(?:'[^']*'|"[^"]*"|`[^`]*`|[^#\r\n]*)\s*(?:#.*)?$/,
  g0: /^\s*(?:export\s+)?[\w.-]+\s*=\s*(?:'[^']*'|"[^"]*"|`[^`]*`|[^#\r\n]*)\s*(?:#.*)?$/,
};
const lines: string[] = []; for (let i = 0; i < 64; i++) lines.push("  export KEY_" + i + ' = "value' + i + '" # note');
const re = R[variant] || R.g18;
function run(n: number): number {
  let h = 0;
  if (variant === "control") { for (let k = 0; k < n; k++) { const m = lines[k & 63]; h = (h + m.length) | 0; } return h; }
  if (variant === "test18") { for (let k = 0; k < n; k++) if (re.test(lines[k & 63])) h++; return h; }
  for (let k = 0; k < n; k++) { const m = re.exec(lines[k & 63]); if (m !== null) h = (h + m.length + (m[1] ? m[1].length : 0)) | 0; }
  return h;
}
run(N / 5 | 0); const t0 = performance.now(); const cs = run(N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
