// Page values the program holds: read, called, written, converted, iterated and awaited.
declare function host_object(): any;
declare function host_later(ms: number, value: any): any;
declare const pageLib: any;
declare const location: any;

const h = host_object();

// Reads: named, computed, indexed and length.
const key = "x";
console.log("read", h.x, h[key], h.list[1], h.list.length, h.nested.deep, h.missing === undefined);

// Calls: a method with its receiver, a detached function, a constructor.
const add = h.add;
console.log("call", h.add(2, 3), h.self() === h, add(4, 5), typeof add, typeof h);
const point = new h.Point(1, 2);
console.log("new", point.sum(), point.x);

// Writes, `in` and `delete`.
h.z = 7;
h.obj = { a: 1, list: [1, 2] };
h.cb = (n: number) => n * 2;
console.log("write", h.readZ(), "z" in h, delete h.z, "z" in h, h.describe(), h.runCb(21));

// Strings and JSON from the page.
console.log("string", String(h.nested), `${h.url}`, "" + h.nested, String(h.list));
console.log("json", JSON.stringify(h.nested), JSON.stringify({ wrap: h.nested, n: 1 }), JSON.stringify([h.list]));

// Destructuring and iteration.
const [count, setCount] = pageLib.useState(5);
console.log("destructure", count, typeof setCount, setCount(6), pageLib.state());
let total = 0;
for (const value of h.list) total += value;
const pairs: string[] = [];
for (const [k, v] of h.map) pairs.push(k + "=" + v);
console.log("iterate", total, pairs.join(","));

// `declare const` globals: one from `__ffiImports`, one from the page itself.
console.log("global", pageLib.version, location.protocol);

// A page error is the program's.
try {
    h.boom();
} catch (e: any) {
    console.log("caught", e instanceof TypeError, e.message);
}

async function main() {
    const value = await host_later(10, "resolved");
    console.log("await", typeof value, value);
    try {
        await h.fails();
    } catch (e: any) {
        console.log("rejected", e instanceof RangeError, e.message);
    }
    console.log("thenable", await h.thenable());
    const all = await Promise.all([host_later(5, 1), host_later(1, 2)]);
    console.log("all", all.join(","));
}
main().then(() => console.log("main done"));
