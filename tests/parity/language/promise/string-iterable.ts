// A String is an iterable of its code points for the Promise combinators and
// AggregateError, whether it is a short inline string or a heap string
// (#17149).
const long = "abcdefghij";
Promise.all("abc" as any).then((r) => console.log("all", r));
Promise.all(long as any).then((r) => console.log("all long", r.length, r[9]));
console.log("agg", new AggregateError("ab" as any).errors);
Promise.allSettled("xy" as any).then((r) => console.log("settled", r.map((x: any) => x.value)));
Promise.race("q" as any).then((r) => console.log("race", r));
Promise.any("z" as any).then((r) => console.log("any", r));
