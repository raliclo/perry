// size: 800
function main(n) {
  let t = ""; for (let i = 0; i < 300; i++) t += "user" + i + "@mail" + (i % 7) + ".example.com; 2026-12-" + (10 + (i % 20)) + " x=" + i + "\n";
  let s = 0;
  for (let r = 0; r < n; r++) {
    const re = /([a-z]+\d+)@([a-z\d.]+)/g; let m; while ((m = re.exec(t)) !== null) s = (s + m[1].length * m[2].length) | 0;
    s = (s + t.replace(/(\d{4})-(\d\d)-(\d\d)/g, "$3.$2.$1").length + t.replace(/x=(\d+)/g, (a, b) => b).length) | 0;
    for (const line of t.split(/\n/)) if (/^user\d*[05]@/.test(line)) s++;
  }
  return s;
}
