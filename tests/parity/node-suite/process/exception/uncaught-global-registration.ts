// The same through the global object.
const name: any = ["uncaught", "Exception"].join("");
globalThis.process.once(name, (e: any) => console.log("listener", e.message));
setTimeout(() => console.log("timer"), 1);
throw new Error("top");
