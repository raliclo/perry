// A source that ends inside a block, string or comment, or that has another
// early error, is a SyntaxError for every way to evaluate it. The parser closes
// an open block and goes on, so `for (;;) {` ran as an endless loop.
import vm from "node:vm";

const hidden = (source: string): string => [...source].join("");
const outcome = (run: () => unknown): string => {
  try {
    const value = run();
    return typeof value === "function" ? "function" : String(value);
  } catch (error) {
    return (error as Error).name;
  }
};

const refused = [
  "{", "{ var q = 1;", "for (;;) {", "function f() {", "try { } catch {", "'a", "/* a",
  "const a;", "var a b", "1++", "({ a = 1 })", "a ?? b || c", "break",
];
for (const text of refused) {
  const source = hidden(text);
  console.log(
    JSON.stringify(text),
    outcome(() => eval(source)),
    outcome(() => (0, eval)(source)),
    outcome(() => new Function(source)),
    outcome(() => vm.runInThisContext(source)),
    outcome(() => new vm.Script(source)),
  );
}

// The same for constant sources, which are compiled ahead of time.
console.log(outcome(() => eval("{")), outcome(() => eval("for (;;) {")), outcome(() => eval("const a;")));
console.log(outcome(() => (0, eval)("{")), outcome(() => (0, eval)("{ var q = 1;")), outcome(() => (0, eval)("1++")));
console.log(outcome(() => new Function("{")), outcome(() => new Function("var a b")), outcome(() => new Function("/* a")));

// Sources that the parser also reports, but that JavaScript accepts.
const accepted = ["{}", "{ 1 } 2", "if (1) function f() {} 5", "if (0) for (a() in {}) ;", "010", "/* a */ 2", "'}'"];
for (const text of accepted) {
  const source = hidden(text);
  console.log(JSON.stringify(text), outcome(() => (0, eval)(source)), outcome(() => vm.runInThisContext(source)), outcome(() => new Function(source)));
}
console.log(outcome(() => (0, eval)("if (0) for (a() in {}) ;")), outcome(() => (0, eval)("{ 3 } 4")));
function target(): boolean {
  return eval("new.target") === undefined;
}
console.log(target());
