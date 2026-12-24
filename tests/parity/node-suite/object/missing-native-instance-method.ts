// #17631: a missing method of an instance that a module's table answers throws,
// and its methods that return undefined are still called.
import assert from "node:assert";
import { createHistogram, monitorEventLoopDelay, PerformanceObserver } from "node:perf_hooks";
import v8 from "node:v8";

const id = (x: any): any => x;
const t = (name: string, f: () => any) => {
  try {
    console.log(name, typeof f());
  } catch (e: any) {
    console.log(name, e instanceof TypeError);
  }
};
const serializer = id(new v8.Serializer());
const histogram = id(createHistogram());
const delay = id(monitorEventLoopDelay());
const observer = id(new PerformanceObserver(() => {}));
const strict = id(new (assert as any).Assert({}));
for (const [name, o] of Object.entries({ serializer, histogram, delay, observer, strict })) {
  const key = "no" + "pe".slice(process.argv.length > 9 ? 1 : 0);
  t(name + " named", () => o.nope());
  t(name + " keyed", () => o[key](1));
  t(name + " optional", () => o.nope?.());
}
t("writeHeader", () => serializer.writeHeader());
t("writeUint32", () => serializer.writeUint32(7));
t("releaseBuffer", () => serializer.releaseBuffer());
t("record", () => histogram.record(5));
t("recordDelta", () => histogram.recordDelta());
t("add", () => histogram.add(createHistogram()));
t("reset", () => histogram.reset());
t("percentile", () => histogram.percentile(50));
t("enable", () => delay.enable());
t("disable", () => delay.disable());
t("observe", () => observer.observe({ entryTypes: ["mark"] }));
t("disconnect", () => observer.disconnect());
t("ok", () => strict.ok(true));
t("equal", () => strict.strictEqual(1, 1));
process.exit(0);
