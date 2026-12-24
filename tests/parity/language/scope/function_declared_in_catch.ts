// A function declared in a catch block is there when the block starts, like in
// any other block.
const show = (name: string, run: () => any) => {
  try {
    console.log(name, run());
  } catch (e: any) {
    console.log(name, e.name);
  }
};

const f = () => { try { throw 1; } catch { g(); function g() { console.log("g ran"); } } };
try { f(); } catch (e: any) { console.log(e.name, e.message); }

show("parameter", () => { try { throw 1; } catch (e) { return g(); function g() { return e; } } });
show("pattern", () => { try { throw { a: 1, b: [2] }; } catch ({ a, b: [b] }: any) { return g(); function g() { return a + b; } } });
show("mutual", () => {
  try { throw 1; } catch {
    return even(3);
    function even(n: number): any { return n ? odd(n - 1) : true; }
    function odd(n: number): any { return n ? even(n - 1) : false; }
  }
});
show("shadows", () => {
  const g = () => "outer";
  let inner: any;
  try { throw 1; } catch { inner = g(); function g() { return "inner"; } }
  return [inner, g()].join();
});
show("captures", () => {
  try { throw 1; } catch {
    let x = 1;
    const first = g();
    x = 2;
    return [first, g()].join();
    function g() { return x; }
  }
});
show("dead zone", () => {
  try { throw 1; } catch {
    g();
    const x = 1;
    function g() { return x; }
  }
});
show("generator", () => { try { throw 1; } catch { return [...g()].join(); function* g() { yield 1; yield 2; } } });
show("async", () => {
  let log = "";
  try { throw 1; } catch { g(); async function g() { log += "ran"; } }
  return log;
});
show("in a loop", () => {
  const all: any[] = [];
  for (const i of [1, 2]) { try { throw i; } catch (e) { all.push(g); function g() { return e; } } }
  return all.map((g) => g()).join();
});
show("after the block", () => {
  const before = typeof g;
  try { throw 1; } catch { function g() {} }
  return [before, typeof g].join();
});

try { throw "top"; } catch (e) { console.log(top1()); function top1() { return e; } }
