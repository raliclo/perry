// A listener registered through an optional chain, under a name the program
// computes, takes an error of the top level. No other registration is here: one
// written plainly would be enough for the whole program.
const name: any = ["uncaught", "Exception"].join("");
process?.on(name, (e: any) => console.log("listener", e.message));
process?.on("exit", (code) => console.log("exit", code));
setTimeout(() => console.log("timer"), 1);
throw new Error("top");
