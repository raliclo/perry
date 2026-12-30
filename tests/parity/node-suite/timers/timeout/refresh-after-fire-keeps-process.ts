// A timer that refreshes itself keeps the process running as long as it is
// ref'd; an unref'd one does not.
let quiet = 0;
const unrefd: any = setTimeout(() => {
  quiet++;
  unrefd.refresh();
}, 2);
unrefd.unref();

let count = 0;
const refd: any = setTimeout(() => {
  if (++count < 5) refd.refresh();
}, 10);
process.on("exit", () => console.log("exit", count, quiet > 1));
