// #16670: the class dead zone across more read forms. An effectful left
// operand of instanceof runs before the class read throws; `ns?.C` and a
// namespace re-exported by name throw like `ns.C`.
import { C } from "./fixtures/class_tdz_forms_16670/owner.ts";
const order: string[] = [];
function lhs(): unknown {
  order.push("lhs");
  return {};
}
try {
  console.log(lhs() instanceof Local);
} catch (e: any) {
  console.log("local", e.constructor.name + ": " + e.message);
}
console.log("order", order.join(","));
class Local {}
console.log("main", typeof C, new Local() instanceof Local);
