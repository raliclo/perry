// parity-skip: owner rule 2026-11-29: interpreted code writes no builtin namespace member; this program has an indirect eval write one
// Indirect eval of a const source replaces console.log: the direct call must read it.
const src = "console.log = function (s) { process.stdout.write(\"patched \" + s + \"\\n\"); }";
(0, eval)(src);
console.log("hello");
