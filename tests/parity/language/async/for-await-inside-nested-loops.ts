// A for await inside nested for...of loops: every way out closes the
// iterators it leaves, innermost first.
const log: string[] = [];

async function* source(name: string) {
  try {
    yield 1;
    yield 2;
    yield 3;
  } finally {
    await null;
    log.push(`${name} closed`);
  }
}

function* outer(name: string, values: number[]) {
  try {
    yield* values;
  } finally {
    log.push(`${name} closed`);
  }
}

type Exit = "none" | "break" | "continue" | "return" | "throw";

async function run(exit: Exit, lists: any[], iterables: boolean) {
  for (const a of lists) {
    for (const b of iterables ? outer("b", [10, 20]) : [10, 20]) {
      for (const c of iterables ? outer("c", [100, 200]) : lists) {
        try {
          for await (const d of source("source")) {
            if (d === 2) {
              if (exit === "break") break;
              if (exit === "continue") continue;
              if (exit === "return") return `returned ${a + b + c + d}`;
              if (exit === "throw") throw new Error(`thrown ${a + b + c + d}`);
            }
            log.push(String(a + b + c + d));
          }
        } finally {
          await null;
          log.push("inner finally");
        }
      }
    }
  }
  return "end";
}

for (const exit of ["none", "break", "continue", "return", "throw"] as Exit[]) {
  for (const iterables of [false, true]) {
    log.length = 0;
    let result: string;
    try {
      result = await run(exit, [1, 2], iterables);
    } catch (error: any) {
      result = error.message;
    }
    console.log(exit, iterables, result, log.join(", "));
  }
}

// The array grows and shrinks while the loop over it waits.
async function changing() {
  const seen: number[] = [];
  const values = [1, 2, 3];
  for (const value of values) {
    for (const _ of [0]) await null;
    seen.push(value);
    if (value === 1) values.push(4, 5);
    if (value === 4) values.length = 4;
  }
  return seen.join();
}
console.log(await changing());

// A generator that yields inside nested loops, left early.
function* pairs(xs: number[], ys: number[]) {
  for (const x of xs) for (const y of ys) {
    try {
      yield x * y;
    } finally {
      log.push(`left ${x} ${y}`);
    }
  }
}
log.length = 0;
for (const product of pairs([1, 2], [3, 4])) if (product === 6) break;
console.log(log.join(", "));
