// A fired timer remembers its unref() however many timers come after it.
const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
const others = () => {
  for (let i = 0; i < 70_000; i++) clearTimeout(setTimeout(() => {}, 1000));
};

const timer: any = setTimeout(() => console.log("fired"), 60_000);
timer.unref();
const short: any = setTimeout(() => console.log("short"), 1);
short.unref();
await wait(20);
others();
console.log("hasRef", short.hasRef(), timer.hasRef());
short.ref();
others();
console.log("hasRef", short.hasRef());
short.unref();
others();
short.refresh();
console.log("refreshed", short.hasRef());
await wait(20);

const held: any = setTimeout(() => console.log("held the process"), 1000);
held.unref();
await wait(1050);
others();
const start = Date.now();
held.refresh();
process.on("exit", () => console.log("exit", held.hasRef(), Date.now() - start < 900));
