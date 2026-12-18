// console.log prints a match array's index, input and groups after its
// elements, at the top level and nested, as node's util.inspect does (#17234).
console.log(["a"].map(String.prototype.match as any, "xa"));
console.log("xa".match(/a/));
console.log({ m: "abc".match(/b(c)/) });
console.log("aaa".match(/a/g));

const tagged: any = [1, 2];
tagged.label = "pair";
console.log(tagged);
const empty: any = [];
empty.only = true;
console.log(empty);
const sparse: any = [];
sparse[5] = "far";
sparse.note = "n";
console.log(sparse);
const hidden: any = [1];
Object.defineProperty(hidden, "secret", { value: 2, enumerable: false });
console.log(hidden);
