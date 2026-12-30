// A timer refreshed in its own callback stays the same async resource and is
// not destroyed. Refreshed after it finished, it is a new one.
import { createHook } from "node:async_hooks";

const events: string[] = [];
const ids: number[] = [];
const note = (name: string) => (id: number) => {
  if (ids.includes(id)) events.push(name + ids.indexOf(id));
};
let seen: any;
const hook = createHook({
  init(id, type, _trigger, resource) {
    if (type !== "Timeout") return;
    ids.push(id);
    note("init")(id);
    if (resource === seen) events.push("same-object");
  },
  before: note("before"),
  after: note("after"),
  destroy: note("destroy"),
}).enable();

let runs = 0;
seen = setTimeout(() => {
  events.push("run");
  if (++runs < 3) seen.refresh();
}, 2);
setTimeout(() => {
  seen.refresh();
  setTimeout(() => {
    hook.disable();
    console.log(events.join("\n"));
  }, 60);
}, 80);
