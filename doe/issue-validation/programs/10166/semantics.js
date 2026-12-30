// The semantic points of #10166's criteria: test() reads and advances lastIndex, a subclass or patched exec is seen, the argument is converted.
const log = [];
for (const flags of ["g", "y", "gy", ""]) { const r = new RegExp("a.", flags); const s = "abxac"; for (let i = 0; i < 5; i++) log.push(flags + ":" + r.test(s) + ":" + r.lastIndex); }
{ const r = /b/g; r.lastIndex = 9; log.push(r.test("abc"), r.lastIndex); r.lastIndex = { valueOf() { log.push("valueOf"); return 1; } }; log.push(r.test("abc"), r.lastIndex); }
class R extends RegExp { exec(s) { log.push("exec " + s); return super.exec(s); } }
log.push(new R("x").test("axb"), new R("x").test("ab"));
{ const r = /q/; r.exec = function (s) { log.push("own exec " + s); return null; }; log.push(r.test("q")); }
{ const r = /q/; r.exec = () => 5; try { r.test("q"); } catch (e) { log.push(e.name); } }
log.push(/^12$/.test(12), /null/.test(null), /undefined/.test(), /o1/.test({ toString() { log.push("toString"); return "o1"; } }));
{ const r = /a/g; Object.freeze(r); try { log.push(r.test("a")); } catch (e) { log.push(e.name); } }
try { /a/.test(Symbol("a")); } catch (e) { log.push(e.name); }
console.log(log.join("\n"));
