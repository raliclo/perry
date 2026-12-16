// Evaluates before owner's body: every read of C here is in its dead zone.
import * as nsOwner from "./owner.ts";
import { C } from "./owner.ts";
import { ns } from "./outer.ts";
const order: string[] = [];
function lhs(): unknown {
  order.push("lhs");
  return {};
}
const reads: [string, () => unknown][] = [
  ["instanceof", () => lhs() instanceof C],
  ["optional namespace", () => typeof nsOwner?.C],
  ["namespace re-exported by name", () => typeof ns.C],
];
for (const [k, f] of reads) {
  try {
    console.log(k, f());
  } catch (e: any) {
    console.log(k, e.constructor.name + ": " + e.message);
  }
}
console.log("order", order.join(","));
