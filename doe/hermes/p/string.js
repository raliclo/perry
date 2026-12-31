// size: 200
function main(n) {
  let h = 0;
  for (let r = 0; r < n; r++) {
    let t = ""; for (let i = 0; i < 2000; i++) t += "item" + (i ^ r) + ",";
    for (let i = 0; i < t.length; i++) h = (Math.imul(h, 31) + t.charCodeAt(i)) | 0;
    const parts = t.split(","); for (let i = 0; i < parts.length; i++) h = (h + parts[i].slice(2, 6).length + t.indexOf(parts[i], i * 8)) | 0;
    h = (h + t.toUpperCase().substring(5, 50).length + parts.join("-").length) | 0;
  }
  return h;
}
