// `import { setTimeout as x } from "node:timers"` binds the module's own
// function, called or read as a value, beside a promises import that keeps
// the name and beside an alias that shadows a different timer global.
import { setTimeout as later, setImmediate as soon, clearTimeout as drop, setInterval as every, clearInterval as stop, clearImmediate as dropSoon } from "node:timers";
import { setTimeout as setInterval } from "node:timers";
import { default as wholeModule } from "node:timers";
import { setTimeout } from "node:timers/promises";
import * as timers from "node:timers";

console.log(typeof later, typeof soon, typeof drop, typeof every, typeof stop, typeof dropSoon, typeof wholeModule);
console.log(later.name, later === timers.setTimeout, every === timers.setInterval, later === wholeModule.setTimeout);

const done = (label: string) => new Promise<void>((resolve) => later((...args: any[]) => { console.log(label, ...args); resolve(); }, 1, "a", 2));
await done("called");
await new Promise<void>((resolve) => later(resolve));
await new Promise<void>((resolve) => soon((x: string) => { console.log("immediate", x); resolve(); }, "b"));

const value: any = later;
await new Promise<void>((resolve) => value((x: string) => { console.log("value", x); resolve(); }, 1, "c"));

drop(later(() => console.log("a cleared timeout ran"), 1));
dropSoon(soon(() => console.log("a cleared immediate ran")));
let ticks = 0;
await new Promise<void>((resolve) => {
  const handle = every(() => { if (++ticks === 2) { stop(handle); resolve(); } }, 1);
});
console.log("ticks", ticks);

let once = 0;
setInterval(() => { once++; }, 1);
console.log("promises", await setTimeout(30, "d"), once);

for (const [name, schedule] of [["setTimeout", later], ["setInterval", every], ["setImmediate", soon]] as [string, any][]) {
  for (const bad of ["text", undefined, 5, {}]) {
    try {
      schedule(bad, 1);
      console.log(name, "accepted", bad);
    } catch (error: any) {
      console.log(name, error.name, error.code);
    }
  }
}
