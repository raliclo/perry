// A `for` head's `let` is one binding per iteration: a closure of an iteration
// shares it with that iteration's test and body, and the update runs on a copy.
// #17701
const show = (name: string, ...values: unknown[]) => console.log(name, ...values);
const cap = (n: number) => { if (n > 20) throw new Error("never ends"); };
function run(name: string, f: () => unknown) {
  try { show(name, f()); } catch (e) { show(name, "threw", (e as Error).message); }
}
run("array update", () => { let n = 0; for (let i = 0; i < 4; [i] = [i + 1]) cap(++n); return n; });
run("object update", () => { let n = 0; for (let i = 0; i < 4; ({ i } = { i: i + 1 })) cap(++n); return n; });
run("nested pattern", () => { let n = 0; for (let i = 0; i < 4; ({ a: [i] } = { a: [i + 1] })) cap(++n); return n; });
run("nested in array", () => { let n = 0; for (let i = 0; i < 4; [{ i }] = [{ i: i + 1 }]) cap(++n); return n; });
run("default", () => { let n = 0; for (let i = 0; i < 4; [i = 9] = [i < 2 ? i + 1 : undefined] as any) cap(++n); return n; });
run("object default", () => { let n = 0; for (let i = 0; i < 4; ({ i = 9 } = (i < 2 ? { i: i + 1 } : {}) as any)) cap(++n); return n; });
run("rest", () => { let s = ""; for (let r = [1, 2, 3]; r.length; [, ...r] = r) s += r.join("") + ";"; return s; });
run("two counters", () => { let s = ""; for (let i = 0, j = 4; i < j; [i, j] = [i + 1, j - 1]) s += i + ":" + j + ";"; return s; });
run("swap", () => { let s = ""; for (let i = 0, j = 5, n = 0; n < 4; [i, j] = [j, i], n++) s += i + ":" + j + ";"; return s; });
run("update writes first of two", () => { let s = ""; for (let i = 0, j = 4; i < 3; [i] = [i + 1], j--) s += i + ":" + j + ";"; return s; });
run("continue", () => { let s = ""; for (let i = 0; i < 6; [i] = [i + 1]) { if (i % 2) continue; s += i; } return s; });
run("labeled continue", () => { let s = ""; outer: for (let i = 0; i < 4; ({ i } = { i: i + 1 })) { for (let j = 0; j < 3; [j] = [j + 1]) { if (j > i) continue outer; s += i + "" + j + ";"; } } return s; });
run("break value", () => { let last = -1; for (let i = 0; ; [i] = [i + 1]) { last = i; if (i === 3) break; } return last; });
run("closures over it", () => { const f: Array<() => number> = []; for (let i = 0; i < 4; [i] = [i + 1]) f.push(() => i); return f.map((g) => g()).join(); });
run("closures over two", () => { const f: Array<() => string> = []; for (let i = 0, j = 9; i < 4; [i, j] = [i + 1, j - 1]) f.push(() => i + ":" + j); return f.map((g) => g()).join(); });
run("closures over two, plain update", () => { const f: Array<() => string> = []; for (let i = 0, j = 9; i < 4; i++, j--) f.push(() => i + ":" + j); return f.map((g) => g()).join(); });
run("closure in body writes", () => { let n = 0; for (let i = 0; i < 4; ) { cap(++n); (() => { i++; })(); } return n; });
run("closure in update writes", () => { let n = 0; for (let i = 0; i < 4; (() => { i++; })()) cap(++n); return n; });
run("closure in test writes", () => { let n = 0; for (let i = 0; (() => i++ < 4)(); ) cap(++n); return n; });
run("kept writers", () => {
  const f: Array<{ bump(): void; get(): number }> = [];
  for (let i = 0; i < 3; i++) f.push({ bump: () => { i += 10; }, get: () => i });
  f[0].bump(); f[0].bump(); f[2].bump();
  return f.map((g) => g.get()).join();
});
run("body write after capture", () => { const f: Array<() => number> = []; for (let i = 0; i < 6; i++) { f.push(() => i); i++; } return f.map((g) => g()).join(); });
run("closure born in the update", () => { const f: Array<() => number> = []; for (let i = 0; i < 3; f.push(() => i), i++); return f.map((g) => g()).join(); });
run("writer kept over the end", () => { let w = () => 0; for (let i = 0; i < 2; i++) w = () => ++i; return [w(), w()].join(); });
run("nested closures", () => { let n = 0; for (let i = 0; i < 4; ) { cap(++n); [0].forEach(() => { (() => { i += 1; })(); }); } return n; });
run("nested loops", () => { let s = ""; for (let i = 0; i < 3; [i] = [i + 1]) for (let j = i; j < 3; ({ j } = { j: j + 1 })) s += i + "" + j + ";"; return s; });
run("same name inside", () => { let s = ""; for (let i = 0; i < 2; [i] = [i + 1]) { for (let i = 7; i < 9; [i] = [i + 1]) s += i; s += i; } return s; });
run("a list grown and shrunk", () => { let s = ""; for (let q = [3]; q.length; (() => { q = q.slice(1); })()) { const h = q[0]; s += h; if (h) q.push(h - 1); } return s; });
run("a list changed in place", () => { let s = ""; for (let q = [3, 1, 2], n = 0; n < 3; [q, n] = [[...q, n], n + 1]) { q.push(7, 8); q.push(...[9]); q.unshift(0); q.splice(1, 1, 5, 6); s += q.join("") + q.pop() + q.shift() + ";"; q.reverse(); q.sort(); s += q.length + ";"; } return s; });
run("a set", () => { let s = ""; for (let t = new Set([1]), n = 0; n < 2; [t, n] = [new Set([n]), n + 1]) { t.add(5).add(6); t.delete(1); s += [...t].join("") + t.size + ";"; } return s; });
run("a list in a class", () => { let a: any[] = [1]; class K { add(v: any) { a.push(v); return a.length; } reset() { a = []; } pop() { return a.pop(); } } const k = new K(); a.push(2); k.add(3); const r = [a.length, k.pop(), a.join()]; k.reset(); a.push(9, 8); a.unshift(7); a.splice(1, 1, 5, 6); return JSON.stringify([r, a.join(), a.shift(), k.add(4)]); });
run("a set in a class", () => { let t = new Set([1]); class K { add(v: any) { t.add(v); return t.size; } reset() { t = new Set(); } } const k = new K(); t.add(2); k.add(3); const n = t.size; k.reset(); t.add(1); return [n, t.size, [...t].join()].join(); });
run("a string", () => { let s = ""; for (let t = "abc"; t; [, t] = [0, t.slice(1)]) s += t + ";"; return s; });
run("pattern in the head", () => { const f: Array<() => string> = []; for (let [i, j] = [0, 9]; i < 3; i++, j--) f.push(() => i + ":" + j); return f.map((g) => g()).join(); });
run("pattern in the head and update", () => { const f: Array<() => string> = []; for (let { i, j } = { i: 0, j: 9 }; i < 3; ({ i, j } = { i: i + 1, j: j - 1 })) f.push(() => i + ":" + j); return f.map((g) => g()).join(); });
run("closure of the head", () => { let s = ""; for (let i = 0, get = () => i; i < 3; [i] = [i + 1]) s += i + "" + get() + ";"; return s; });
run("class captures two", () => {
  const f: Array<() => string> = [];
  for (let i = 0, j = 5; i < 3; [i, j] = [i + 1, j - 1]) f.push(() => new (class { get() { return i + ":" + j; } bump() { j += 10; return this; } })().bump().get());
  return f.map((g) => g()).join();
});
run("class in the body", () => {
  const f: Array<() => number> = [];
  for (let i = 0; i < 3; [i] = [i + 1]) { class C { get() { return i; } bump() { i += 10; } } const c = new C(); if (i === 1) f.push(() => { c.bump(); return c.get(); }); else f.push(() => c.get()); }
  return f.map((g) => g()).join();
});
run("sum over a typed counter", () => { const a = [1, 2, 3, 4]; let s = 0; for (let i = 0; i < a.length; [i] = [i + 1]) s += a[i]; return s; });
function* g() { for (let i = 0; i < 3; [i] = [i + 1]) yield i; for (let i = 0; i < 3; ({ i } = { i: i + 1 })) yield () => i; }
run("generator", () => [...g()].map((v) => (typeof v === "function" ? v() : v)).join());
async function a1() { let s = ""; for (let i = 0; i < 4; [i] = [i + 1]) { await null; s += i; } return s; }
async function a2() { const f: Array<() => number> = []; for (let i = 0; i < 4; ({ i } = { i: i + 1 })) { await null; f.push(() => i); } return f.map((g) => g()).join(); }
async function a3() { let n = 0; for (let i = 0; i < 4; ) { cap(++n); await null; (() => { i++; })(); } return n; }
async function a4() { let s = ""; for (let i = 0, j = 3; i < 4; [i, j] = [await (i + 1), j - 1]) s += i + ":" + j + ";"; return s; }
async function a5() { const f: Array<() => number> = []; for (let i = 0; i < 3; i++) { f.push(() => (i += 10)); await null; } return f.map((g) => g()).join(); }
async function a6() { const f: Array<() => string> = []; for (let i = 0, j = 5; i < 3; i++, j--) { await null; f.push(() => i + ":" + j); } return f.map((g) => g()).join(); }
(async () => {
  for (const [name, f] of Object.entries({ a1, a2, a3, a4, a5, a6 })) {
    try { show(name, await (f as () => Promise<unknown>)()); } catch (e) { show(name, "threw", (e as Error).message); }
  }
})();
// module level
let n = 0;
for (let i = 0; i < 4; [i] = [i + 1]) if (++n > 20) break;
show("module array", n);
n = 0;
for (let i = 0; i < 4; ({ i } = { i: i + 1 })) if (++n > 20) break;
show("module object", n);
const kept: Array<() => string> = [];
for (let i = 0, j = 9; i < 3; i++, j--) kept.push(() => i + ":" + j);
show("module closures over two", kept.map((g) => g()).join());
const kept2: Array<() => string> = [];
for (let [i, j] = [0, 9]; i < 3; [i, j] = [i + 1, j - 1]) kept2.push(() => i + ":" + j);
show("module pattern", kept2.map((g) => g()).join());
