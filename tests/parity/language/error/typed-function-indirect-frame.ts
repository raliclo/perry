// #17254: a typed function called through a value is one frame, and recursion through a value keeps every frame.
function add(a: number, b: number): number { throw new Error("x"); }
function indirect(fs: Array<(a: number, b: number) => number>) { return fs[0](1, 2); }
function down(n: number): number { if (n === 0) throw new Error("r"); return table[0](n - 1); }
const table: Array<(n: number) => number> = [down];
const keep = ["add", "indirect", "down"];
function names(stack: string): string {
  return stack.split("\n").slice(1)
    .map((l: string) => (l.trim().split(" ")[1] || "").split(".").pop() || "")
    .filter((n: string) => keep.includes(n)).join(",");
}
try { indirect([add]); } catch (e: any) { console.log(names(e.stack)); }
try { table[0](2); } catch (e: any) { console.log(names(e.stack)); }
