"""Write none.ts, flat.ts, wide.ts and nested.ts: 0 or 40 functions that hash a string, in one loop or in three."""
flat = "for (let c = 0; c < s.length; c++) h = (h * 31 + s.charCodeAt(c)) & 0xffffff;"
wide = "let t = 0; for (let c = 0; c < s.length; c++) { t = h * 31 + s.charCodeAt(c); h = t & 0xffffff; }"
nested = "for (let a = 0; a < n; a++) for (let b = 0; b < m; b++) for (let c = 0; c < s.length; c++) h = (h * 31 + s.charCodeAt(c) + b) & 0xffffff;"
for name, loop, count in [("none", "", 1), ("flat", flat, 40), ("wide", wide, 40), ("nested", nested, 40)]:
    with open(name + ".ts", "w") as f:
        for i in range(count): f.write(f"export function f{i}(s: string, n: any, m: any) {{ let h = {i}; {loop} return h; }}\n")
        f.write("const q: any = JSON.parse('[\"abcdefgh\",2,3]'); let r = 0;\n")
        for i in range(count): f.write(f"r += f{i}(q[0], q[1], q[2]);\n")
        f.write("console.log(r);\n")
