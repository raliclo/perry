// What `assert.throws`, `rejects`, `doesNotThrow` and `doesNotReject` accept as
// a match, and what they throw when the second argument itself is wrong.
import assert from "node:assert";

function report(error: any): string {
  if (error === null || typeof error !== "object") return `threw ${String(error)}`;
  return `threw ${error.name} ${error.code ?? "-"}`;
}
function check(label: string, run: () => void): void {
  try {
    run();
    console.log(label, "ok");
  } catch (error) {
    console.log(label, report(error));
  }
}
async function checkAsync(label: string, run: () => Promise<void>): Promise<void> {
  try {
    await run();
    console.log(label, "ok");
  } catch (error) {
    console.log(label, report(error));
  }
}
const fail = (value: unknown) => (): never => {
  throw value;
};
const any = (value: unknown): any => value;

class HttpError extends Error {
  status: number;
  constructor(message: string, status: number) {
    super(message);
    this.status = status;
  }
}
class Other {
  own = 1;
}
const http = (): any => Object.assign(new HttpError("x", 503), { code: "ERR", detail: undefined });

// A string is the failure message, unless it is the thrown message.
check("string other", () => assert.throws(fail(new Error("x")), "label"));
check("string same message", () => assert.throws(fail(new Error("x")), "x"));
check("string same primitive", () => assert.throws(fail("x"), "x"));
check("string other primitive", () => assert.throws(fail("x"), "y"));
check("string and message", () => assert.throws(fail(new Error("x")), any("a"), "b"));
check("string no throw", () => assert.throws(() => {}, "x"));
for (const value of [1, 0, true, false, 1n, Symbol("s")]) {
  check(`primitive ${String(value)}`, () => assert.throws(fail(new Error("x")), any(value)));
}
check("null", () => assert.throws(fail(new Error("x")), any(null)));

// Every key of an object validator, compared as isDeepStrictEqual does.
check("key equal", () => assert.throws(fail(http()), { status: 503 }));
check("key loose", () => assert.throws(fail(http()), { status: "503" }));
check("key null", () => assert.throws(fail(http()), { status: 503, code: null }));
check("key undefined", () => assert.throws(fail(http()), { status: 503, code: undefined }));
check("key undefined, present", () => assert.throws(fail(http()), { status: 503, detail: undefined }));
check("key undefined, absent", () => assert.throws(fail(http()), { status: 503, missing: undefined }));
check("only undefined, present", () => assert.throws(fail(http()), { detail: undefined }));
check("key NaN", () => assert.throws(fail({ n: NaN }), { n: NaN }));
check("key -0", () => assert.throws(fail({ n: 0 }), { n: -0 }));
check("key deep", () => assert.throws(fail({ info: { a: [1, 2] } }), { info: { a: [1, 2] } }));
check("key deep loose", () => assert.throws(fail({ info: { a: [1] } }), { info: { a: ["1"] } }));
check("key inherited", () => assert.throws(fail(http()), { name: "Error", message: "x" }));
check("key regexp", () => assert.throws(fail(http()), { message: /^x$/ }));
check("key regexp miss", () => assert.throws(fail(http()), { message: /y/ }));
check("key regexp number", () => assert.throws(fail(http()), { status: /503/ }));
check("key regexp equal", () => assert.throws(fail({ re: /a/g }), { re: /a/g }));
check("empty object", () => assert.throws(fail(http()), {}));
check("thrown primitive", () => assert.throws(fail("x"), { length: 1 }));
check("thrown function", () => assert.throws(fail(function named() {}), { name: "named" }));
check("array", () => assert.throws(fail(["a"]), any(["a"])));
check("hidden key", () =>
  assert.throws(fail(http()), Object.defineProperty({ code: "ERR" }, "message", { value: "y", enumerable: false })));

// An Error validator adds its name and message.
check("error equal", () => assert.throws(fail(new TypeError("a")), new TypeError("a")));
check("error message", () => assert.throws(fail(new TypeError("a")), new TypeError("b")));
check("error name", () => assert.throws(fail(new TypeError("a")), new RangeError("a")));
check("error own key", () => assert.throws(fail(http()), new HttpError("x", 500)));

// Constructors match by `instanceof`, not by name.
check("class", () => assert.throws(fail(http()), HttpError));
check("base class", () => assert.throws(fail(http()), Error));
check("builtin", () => assert.throws(fail(new TypeError("a")), TypeError));
check("other builtin", () => assert.throws(fail(new TypeError("a")), RangeError));
check("only the name", () => assert.throws(fail({ name: "TypeError" }), TypeError));
check("primitive, Error", () => assert.throws(fail("x"), Error));
check("not an error class", () => assert.throws(fail(new Error("x")), any(Other)));
check("same-named function", () => {
  const own = { TypeError: function (): boolean { return false; } }.TypeError;
  assert.throws(fail(new TypeError("a")), any(own));
});

// Validation functions: only `true` matches, and what they throw escapes.
check("arrow true", () => assert.throws(fail(new Error("x")), () => true));
check("arrow truthy", () => assert.throws(fail(new Error("x")), any(() => 1)));
check("function throws", () => assert.throws(fail(new Error("x")), function (): boolean { throw new RangeError("v"); }));
check("arrow throws", () => assert.throws(fail(new Error("x")), () => { throw new RangeError("v"); }));
check("receiver", () =>
  assert.throws(fail(new Error("x")), function (this: any): boolean { return typeof this === "object" && Object.keys(this).length === 0; }));
const trap: any = () => true;
trap.prototype = {};
Object.defineProperty(trap, Symbol.hasInstance, { value() { throw new SyntaxError("hook"); } });
check("hasInstance throws", () => assert.throws(fail(new Error("x")), trap));
const noProto: any = () => true;
Object.defineProperty(noProto, Symbol.hasInstance, { value() { throw new SyntaxError("hook"); } });
check("hasInstance unused", () => assert.throws(fail(new Error("x")), noProto));
const getter = { get code() { throw new RangeError("getter"); } };
check("getter throws", () => assert.throws(fail(http()), getter));

// `doesNotThrow` takes a function or a RegExp, and rethrows what does not match.
check("not: match", () => assert.doesNotThrow(fail(new TypeError("a")), TypeError));
check("not: other", () => assert.doesNotThrow(fail(new TypeError("a")), any(RangeError)));
check("not: only the name", () => assert.doesNotThrow(fail(new RangeError("a")), any(() => false)));
check("not: regexp", () => assert.doesNotThrow(fail(new TypeError("a")), /a/));
check("not: string", () => assert.doesNotThrow(fail(new TypeError("a")), "a"));
check("not: object", () => assert.doesNotThrow(fail(new TypeError("a")), any({ message: "a" })));
check("not: number", () => assert.doesNotThrow(fail(new TypeError("a")), any(1)));
check("not: validator throws", () => assert.doesNotThrow(fail(new TypeError("a")), any(() => { throw new RangeError("v"); })));
check("not: nothing thrown", () => assert.doesNotThrow(() => {}, any({})));

async function main(): Promise<void> {
  const reject = (value: unknown) => (): Promise<never> => Promise.reject(value);
  await checkAsync("rejects key", () => assert.rejects(reject(http()), { status: 503 }));
  await checkAsync("rejects loose", () => assert.rejects(reject(http()), { status: "503" }));
  await checkAsync("rejects null", () => assert.rejects(reject(http()), { status: 503, code: null }));
  await checkAsync("rejects same message", () => assert.rejects(reject(new Error("x")), "x"));
  await checkAsync("rejects string and message", () => assert.rejects(reject(new Error("x")), any("a"), "b"));
  await checkAsync("rejects empty object", () => assert.rejects(reject(http()), {}));
  await checkAsync("rejects validator throws", () => assert.rejects(reject(http()), () => { throw new RangeError("v"); }));
  await checkAsync("rejects getter throws", () => assert.rejects(reject(http()), getter));
  await checkAsync("rejects hasInstance", () => assert.rejects(reject(http()), trap));
  await checkAsync("rejects error message", () => assert.rejects(reject(new TypeError("a")), new TypeError("b")));
  await checkAsync("rejects fulfilled", () => assert.rejects(Promise.resolve(1), "x"));
  await checkAsync("rejects thrown early", () => assert.rejects(fail(new RangeError("sync")) as any, RangeError));
  await checkAsync("not rejects match", () => assert.doesNotReject(reject(new TypeError("a")), TypeError));
  await checkAsync("not rejects other", () => assert.doesNotReject(reject(new TypeError("a")), any(RangeError)));
  await checkAsync("not rejects object", () => assert.doesNotReject(reject(new TypeError("a")), any({ message: "a" })));
  await checkAsync("not rejects validator throws", () => assert.doesNotReject(reject(new TypeError("a")), any(() => { throw new RangeError("v"); })));
  await checkAsync("not rejects thrown early", () => assert.doesNotReject(fail(new RangeError("sync")) as any));
}
main();
