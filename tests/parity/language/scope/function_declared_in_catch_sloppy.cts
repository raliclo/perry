// Outside strict mode the function name is also a `var` of the enclosing function,
// which gets the function when the declaration runs (Annex B.3.2).
const show = (name: string, run: () => any) => { try { console.log(name, run()); } catch (e: any) { console.log(name, e.name); } };
show("after", () => { const before = typeof g; try { throw 1; } catch { function g() { return "g"; } } return [before, typeof g].join(); });
show("not run", () => { try { } catch { function g() { return "g"; } } return typeof g; });
show("inside", () => { try { throw 1; } catch { g = 1 as any; function g() { return "g"; } } return typeof g; });
show("inside later", () => { try { throw 1; } catch { function g() { return "g"; } g = 1 as any; } return typeof g; });
show("parameter", () => { return ((g: any) => { try { throw 1; } catch { function g() { return "g"; } } return typeof g; })(1); });
show("let outside", () => { let g = 1; try { throw 1; } catch { function g() { return "g"; } } return typeof g; });
show("captured", () => { const late = () => typeof g; try { throw 1; } catch { function g() { return "g"; } } return late(); });
try { throw 1; } catch { function top1() { return "t"; } }
console.log(typeof top1);
