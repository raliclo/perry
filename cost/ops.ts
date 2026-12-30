// argv: kind, count. Each kind constructs one class `count` times.
let sink: any = 0;
class M0 { n = 0 }
class M1 { n: number; constructor(n: number) { this.n = n } }
class M2 extends M1 { m = 1 }
class M3 extends Array<any> {}
class M4 extends M3 {}
const runs: Record<string, (N: number) => void> = {};
runs["module plain"] = (N) => { for (let i = 0; i < N; i++) sink = new M0() };
runs["module written"] = (N) => { for (let i = 0; i < N; i++) sink = new M1(i) };
runs["module two levels"] = (N) => { for (let i = 0; i < N; i++) sink = new M2(i) };
runs["module two below Array"] = (N) => { for (let i = 0; i < N; i++) sink = new M4(i, i) };
{
  class B0 { n = 0 }
  class B1 { n: number; constructor(n: number) { this.n = n } }
  class B2 extends B1 { m = 1 }
  class B3 extends B1 { m: number; constructor(n: number) { super(n); this.m = n } }
  class B4 extends B2 { k = 2 }
  class A1 extends Array<any> {}
  class A2 extends A1 {}
  class A3 extends A2 {}
  class E1 extends Error {}
  class E2 extends E1 {}
  runs["block plain"] = (N) => { for (let i = 0; i < N; i++) sink = new B0() };
  runs["block written"] = (N) => { for (let i = 0; i < N; i++) sink = new B1(i) };
  runs["block two levels, default"] = (N) => { for (let i = 0; i < N; i++) sink = new B2(i) };
  runs["block two levels, written"] = (N) => { for (let i = 0; i < N; i++) sink = new B3(i) };
  runs["block three levels, default"] = (N) => { for (let i = 0; i < N; i++) sink = new B4(i) };
  runs["block one below Array"] = (N) => { for (let i = 0; i < N; i++) sink = new A1(i, i) };
  runs["block two below Array"] = (N) => { for (let i = 0; i < N; i++) sink = new A2(i, i) };
  runs["block three below Array"] = (N) => { for (let i = 0; i < N; i++) sink = new A3(i, i) };
  runs["block two below Error"] = (N) => { for (let i = 0; i < N; i++) sink = new E2("m") };
}
if (process.argv[2] === "list") console.log(Object.keys(runs).join("\n"));
else runs[process.argv[2]](Number(process.argv[3]));
if (sink === 12345.5) console.log(sink);
