import { format } from "node:util";

for (const value of [
  1n, -5n, 0n, -0, 0, 1.5, "s", true, null, undefined, Symbol("q"),
  new String("x"), new Number(3), new Boolean(false), Object(1n), Object(Symbol("z")),
] as any[]) {
  console.log(format("%s", value));
}
console.log(format("%s-%s", 10n, "x", 3n));
console.log("%s|%s", 7n, new String("y"));
