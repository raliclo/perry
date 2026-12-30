// The async resource of a fired timer ends with its callback, before the
// callback's microtasks and before a listener of 'uncaughtException' hears of
// its throw. A refresh there starts a new resource in the caller's context.
import { AsyncLocalStorage, createHook } from "node:async_hooks";

const events: string[] = [];
const ids: number[] = [];
const note = (name: string) => (id: number) => {
  if (ids.includes(id)) events.push(name + ids.indexOf(id));
};
const hook = createHook({
  init(id, type) {
    if (type !== "Timeout") return;
    ids.push(id);
    note("init")(id);
  },
  before: note("before"),
  after: note("after"),
  destroy: note("destroy"),
}).enable();
const store = new AsyncLocalStorage<string>();
const steps: [string, () => void][] = [];
const next = () => {
  const step = steps.shift();
  if (!step) return hook.disable();
  step[1]();
  setTimeout(() => {
    console.log(`${step[0]}: ${events.splice(0).join(" ")}`);
    next();
  }, 60);
};

let runs = 0;
steps.push(["microtask", () => {
  const timer: any = store.run("made", () => setTimeout(() => {
    events.push(`run-${store.getStore()}`);
    if (++runs < 3) store.run(`job${runs}`, () => queueMicrotask(() => timer.refresh()));
  }, 2));
}]);

let thrower: any;
let throws = 0;
process.on("uncaughtException", (error) => {
  events.push(`${error.message}-${store.getStore()}`);
  if (error.message === "listener") thrower.refresh();
});
steps.push(["listener", () => {
  thrower = store.run("thrower", () => setTimeout(() => {
    events.push("run");
    if (++throws < 2) throw new Error("listener");
  }, 2));
}]);
steps.push(["callback that throws", () => {
  let turns = 0;
  const timer: any = setTimeout(() => {
    if (++turns < 3) timer.refresh();
    throw new Error(`own${turns}`);
  }, 2);
}]);
next();
