// An 'unhandledRejection' listener takes errors no statement of the program
// throws; what it stores is read afterwards.
class Seen { name: any = 1; reason: any = null; promise: any = null; }
const o: any = process.argv.length > 100 ? {} : undefined;
const show = (label: string, seen: Seen) => {
  console.log(label, seen.name + 1, seen.reason === null, seen.reason instanceof TypeError, seen.promise instanceof Promise);
};

const first = new Seen();
process.once("unhandledRejection", (reason: any, promise: any) => {
  first.name = "s" + reason.name;
  first.reason = reason;
  first.promise = promise;
});
(async () => o.x)();

const second = new Seen();
setTimeout(() => {
  show("async function", first);
  process.on("unhandledRejection", (reason: any, promise: any) => {
    second.name = "s" + reason.name;
    second.reason = reason;
    second.promise = promise;
  });
  Promise.resolve().then(() => o.x);
}, 1);
setTimeout(() => show("then callback", second), 20);
