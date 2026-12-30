// lru-cache style private members vs identical public members
const variant = process.argv[2] || "private"; const N = Number(process.argv[3] || "1000000");
class Priv { #n = 0; #arr: number[] = [1, 2, 3]; #bump(x: number) { this.#n = this.#n + x; } step(i: number) { this.#bump(this.#arr[i % 3]); return this.#n; } }
class Pub { n = 0; arr: number[] = [1, 2, 3]; bump(x: number) { this.n = this.n + x; } step(i: number) { this.bump(this.arr[i % 3]); return this.n; } }
class PrivField { #n = 0; step(i: number) { this.#n = (this.#n + i) | 0; return this.#n; } }
class PrivMethod { n = 0; #bump(x: number) { this.n = (this.n + x) | 0; } step(i: number) { this.#bump(i); return this.n; } }
const p = new Priv(), q = new Pub(), pf = new PrivField(), pm = new PrivMethod();
const V: Record<string, (n: number) => number> = {
  private(n) { let a = 0; for (let i = 0; i < n; i++) a = p.step(i); return a; },
  public(n) { let a = 0; for (let i = 0; i < n; i++) a = q.step(i); return a; },
  private_field_rw(n) { let a = 0; for (let i = 0; i < n; i++) a = pf.step(i); return a; },
  private_method_call(n) { let a = 0; for (let i = 0; i < n; i++) a = pm.step(i); return a; },
};
V[variant](N / 5 | 0); const t0 = performance.now(); const cs = V[variant](N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
