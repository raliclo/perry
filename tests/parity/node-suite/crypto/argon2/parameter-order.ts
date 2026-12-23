import { argon2, argon2Sync } from "node:crypto";

// Every parameter is read and checked, in node's order, before any is copied.
const base = {
  message: "password",
  nonce: "0123456789abcdef",
  parallelism: 1,
  tagLength: 16,
  memory: 8,
  passes: 1,
};
function report(label: string, parameters: any) {
  for (const [form, run] of [
    ["sync", () => argon2Sync("argon2id", parameters)],
    ["async", () => argon2("argon2id", parameters, () => {})],
  ] as const) {
    try {
      run();
      console.log(label, form, "ok");
    } catch (e: any) {
      console.log(label, form, "throw", e.name, e.code, e.message);
    }
  }
}

report("message before nonce", { ...base, message: 1, nonce: 1 });
report("nonce before parallelism", { ...base, nonce: "short", parallelism: 0 });
report("parallelism before tagLength", { ...base, parallelism: 0, tagLength: 1 });
report("tagLength before memory", { ...base, tagLength: 1, memory: 1 });
report("tagLength before passes", { ...base, tagLength: 1, passes: 0 });
report("memory before passes", { ...base, memory: 1, passes: 0 });
report("passes before secret", { ...base, passes: 0, secret: 1 });
report("secret before associatedData", { ...base, secret: 1, associatedData: 1 });
report("memory for the parallelism", { ...base, parallelism: 2, memory: 15 });
for (const value of [null, "1", true, 8.5, NaN, undefined]) {
  report(`memory ${value}`, { ...base, memory: value });
}
for (const value of [null, true, undefined, {}]) {
  report(`message ${value}`, { ...base, message: value });
}

function parameters(getters: Record<string, () => unknown>) {
  const result = { ...base };
  for (const [name, get] of Object.entries(getters)) {
    Object.defineProperty(result, name, { get });
  }
  return result as any;
}

const log: string[] = [];
const names = ["associatedData", "secret", "nonce", "message", "passes", "memory", "tagLength", "parallelism"];
argon2Sync("argon2id", parameters(Object.fromEntries(names.map((name) => [name, () => {
  log.push(name);
  return (base as any)[name];
}]))));
console.log("read:", log.join(","));

report("getter throws", parameters({
  associatedData() {
    throw new RangeError("from the getter");
  },
}));

// A getter that changes a value read before it is seen.
const expected = argon2Sync("argon2id", { ...base, message: Buffer.alloc(8, 9), secret: Buffer.alloc(4, 9) });
const mutating = () => {
  const message = Buffer.alloc(8, 1);
  const secret = Buffer.alloc(4, 1);
  return parameters({
    message: () => message,
    secret: () => secret,
    associatedData() {
      message.fill(9);
      secret.fill(9);
    },
  });
};
console.log("changed sync:", argon2Sync("argon2id", mutating()).equals(expected));
argon2("argon2id", mutating(), (err, key) => console.log("changed async:", err, key.equals(expected)));
