import { Parser } from "acorn";
let src = "";
for (let i = 0; i < 400; i++) src += `function f${i}(a, b) { const c = a * ${i} + b; if (c > ${i}) { return [c, { x: c, y: "s${i}" }]; } for (let k = 0; k < c; k++) { a += k % 3; } return a ? b : c; }\n`;
const N = Number(process.argv[3] || 10);
let n = 0, t0 = performance.now();
for (let i = 0; i < N; i++) { const t: any = Parser.parse(src, { ecmaVersion: 2022 }); n += t.body.length + t.end; }
if (process.env.TIMING) console.error("ns", (performance.now() - t0) * 1e6 / N);
console.log("npm", n);
