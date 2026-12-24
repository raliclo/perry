// #18075: a loop-body binding that a closure changes in place (`push`, `pop`,
// `Set.add`, ...) or whose initializer is an `await` was one binding for all
// iterations of a loop that suspends: a late callback of one iteration changed
// the array of another.
//
// Nine iterations on purpose: a shorter static loop is unrolled, which gives
// every copy bindings of its own.

const wait = (ms = 0) => new Promise<void>((r) => setTimeout(r, ms));
const later = async <T>(v: T) => {
  await wait();
  return v;
};
const N = [1, 2, 3, 4, 5, 6, 7, 8, 9];

// `late` runs after the last iteration, `read` after that.
async function run(name: string, body: (late: any[], read: any[]) => Promise<void>) {
  const late: any[] = [];
  const read: any[] = [];
  await body(late, read);
  const got = late.map((f, i) => f(i));
  console.log(name, JSON.stringify(read.map((f) => f())), JSON.stringify(got));
}

// --- the reported program -----------------------------------------------------
async function reported() {
  for (const a of [1, 2, 3, 4]) {
    const log: string[] = [];
    wait(200).then(() => log.push("late " + a));
    await wait(80);
    console.log("reported", a, log.join());
  }
}

// --- every mutation that is compiled for a named local ------------------------
async function mutations() {
  await run("push", async (late, read) => {
    for (const a of N) {
      const x: any[] = [a];
      late.push((v: any) => x.push(v));
      await wait();
      read.push(() => x);
    }
  });
  await run("push spread", async (late, read) => {
    for (const a of N) {
      const x: any[] = [a];
      late.push((v: any) => {
        const more = N.slice(0, v);
        return x.push(...more);
      });
      await wait();
      read.push(() => x);
    }
  });
  await run("pop", async (late, read) => {
    for (const a of N) {
      const x: any[] = [a, a * 10];
      late.push(() => x.pop());
      await wait();
      read.push(() => x);
    }
  });
  await run("shift", async (late, read) => {
    for (const a of N) {
      const x: any[] = [a, a * 10];
      late.push(() => x.shift());
      await wait();
      read.push(() => x);
    }
  });
  await run("unshift", async (late, read) => {
    for (const a of N) {
      const x: any[] = [a];
      late.push((v: any) => x.unshift(v));
      await wait();
      read.push(() => x);
    }
  });
  await run("splice", async (late, read) => {
    for (const a of N) {
      const x: any[] = [a, a * 10];
      late.push((v: any) => x.splice(0, 1, v, v).length);
      await wait();
      read.push(() => x);
    }
  });
  await run("copyWithin", async (late, read) => {
    for (const a of N) {
      const x: any[] = [a, a * 10, a * 100];
      late.push(() => x.copyWithin(0, 1) === x);
      await wait();
      read.push(() => x);
    }
  });
  await run("Set.add", async (late, read) => {
    for (const a of N) {
      const x = new Set<any>([a]);
      late.push((v: any) => x.add("v" + v) === x);
      await wait();
      read.push(() => [...x]);
    }
  });
}

// --- the initializer is an await ----------------------------------------------
async function awaitedInitializers() {
  await run("await init, push", async (late, read) => {
    for (const a of N) {
      const x: any[] = await later([a]);
      late.push((v: any) => x.push(v));
      await wait();
      read.push(() => x);
    }
  });
  await run("await init, number", async (late, read) => {
    for (const a of N) {
      let x = await later(a * 10);
      late.push((v: any) => (x += v));
      await wait();
      read.push(() => x);
    }
  });
  await run("await init, string, last statement", async (late, read) => {
    for (const a of N) {
      let x = await later("s" + a);
      read.push(() => x);
      late.push((v: any) => (x += v));
    }
  });
  await run("await init, captured before", async (late, read) => {
    for (const a of N) {
      read.push(() => x);
      late.push((v: any) => add(v));
      let x = await later(a * 10);
      function add(v: number) {
        return (x += v);
      }
    }
  });
}

// --- one iteration still shares one binding -----------------------------------
async function sharedWithinAnIteration() {
  await run("around the awaits", async (late, read) => {
    for (const a of N) {
      const x: any[] = [];
      for (let i = 0; i < 20; i++) x.push(a); // grows before the capture
      late.push((v: any) => x.push(v));
      await wait();
      for (let i = 0; i < 20; i++) x.push(-a); // and after the suspend
      await wait();
      read.push(() => [x.length, x[0], x[39], x[40]]);
    }
  });
  await run("reassigned and pushed", async (late, read) => {
    for (const a of N) {
      let x: any[] = [a];
      late.push((v: any) => {
        x = x.slice();
        return x.push(v);
      });
      await wait();
      x.push("body");
      read.push(() => x);
    }
  });
  await run("await in the argument", async (late, read) => {
    for (const a of N) {
      const x: any[] = [a];
      late.push((v: any) => x.push(v));
      x.push(await later(a * 2));
      read.push(() => x);
    }
  });
  await run("the argument replaces the receiver", async (late, read) => {
    for (const a of N) {
      let x: any[] = [a];
      const old = x;
      late.push((v: any) => x.push(((x = [v]), v)));
      await wait();
      read.push(() => [old, x]);
    }
  });
  await run("function declaration", async (late, read) => {
    for (const a of N) {
      let early = "";
      try {
        get();
      } catch (e: any) {
        early = e.name;
      }
      const x: any[] = [a, early];
      function get() {
        return x;
      }
      late.push((v: any) => x.push(v));
      await wait();
      x.push(0);
      read.push(() => get());
    }
  });
}

// --- the method the receiver holds --------------------------------------------
async function ownMethods() {
  class Loud extends Array {
    push(...v: any[]) {
      return super.push(...v.map((s) => s + "!"));
    }
  }
  await run("subclass", async (late, read) => {
    for (const a of N) {
      const x: any[] = new Loud();
      late.push((v: any) => x.push(v));
      await wait();
      x.push(a);
      read.push(() => [...x]);
    }
  });
  await run("own push", async (late, read) => {
    for (const a of N) {
      const x: any = [a];
      x.push = function (v: any) {
        this[0] += v;
        return "own";
      };
      late.push((v: any) => x.push(v));
      await wait();
      read.push(() => [...x]);
    }
  });
  await run("frozen", async (late, read) => {
    for (const a of N) {
      const x: any = Object.freeze([a]);
      late.push((v: any) => {
        try {
          return x.push(v);
        } catch (e: any) {
          return e.name;
        }
      });
      await wait();
      read.push(() => x);
    }
  });
}

// --- other loops and functions ------------------------------------------------
async function* asyncGen(late: any[], read: any[]) {
  for (const a of N) {
    const x: any[] = [a];
    late.push((v: any) => x.push(v));
    yield a;
    await wait();
    read.push(() => x);
  }
}
function* gen(late: any[], read: any[]): any {
  for (const a of N) {
    const x: any[] = [a];
    late.push((v: any) => x.push(v));
    x.push(yield a);
    let y = yield a;
    late.push((v: any) => (y += v));
    read.push(() => [x, y]);
  }
}
class Rows {
  rows: any[] = [];
  async go(late: any[]) {
    for (const a of N) {
      const x: any[] = [a];
      late.push((v: any) => x.push(v));
      await wait();
      this.rows.push(x);
    }
  }
}
async function otherForms() {
  await run("for", async (late, read) => {
    for (let i = 0; i < 9; i++) {
      const x: any[] = [i];
      late.push((v: any) => x.push(v));
      await wait();
      read.push(() => x);
    }
  });
  await run("while", async (late, read) => {
    let i = 0;
    while (i < 9) {
      const x: any[] = [i++];
      late.push((v: any) => x.push(v));
      await wait();
      read.push(() => x);
    }
  });
  await run("for await, if, try", async (late, read) => {
    for await (const a of N) {
      if (a !== 5) {
        try {
          const x: any[] = [a];
          late.push((v: any) => x.push(v));
          await wait();
          read.push(() => x);
        } finally {
          await wait();
        }
      }
    }
  });
  await run("labelled", async (late, read) => {
    outer: for (const a of N) {
      for (const b of [1, 2, 3]) {
        const x: any[] = [a, b];
        late.push((v: any) => x.push(v));
        await wait();
        read.push(() => x);
        if (b === 2) continue outer;
        if (a === 4) break outer;
      }
    }
  });
  await run("async generator", async (late, read) => {
    for await (const _ of asyncGen(late, read)) {
      // drain
    }
  });
  await run("generator", async (late, read) => {
    const g = gen(late, read);
    let r = g.next();
    while (!r.done) r = g.next("y" + r.value);
  });
  await run("method", async (late, read) => {
    const rows = new Rows();
    await rows.go(late);
    read.push(() => rows.rows);
  });
}

// --- one binding for the whole loop stays one binding ---------------------------
async function staysShared() {
  await run("var", async (late, read) => {
    for (const a of N) {
      var x: any[] = [a];
      late.push((v: any) => x.push(v));
      await wait();
      read.push(() => x.length);
    }
  });
  await run("declared outside", async (late, read) => {
    const x: any[] = [];
    for (const a of N) {
      late.push((v: any) => x.push(v));
      await wait();
      x.push(a);
    }
    read.push(() => x);
  });
}

await reported();
await mutations();
await awaitedInitializers();
await sharedWithinAnIteration();
await ownMethods();
await otherForms();
await staysShared();

// --- the top level of a module --------------------------------------------------
const late: any[] = [];
const read: any[] = [];
for (const a of N) {
  const x: any[] = [a];
  let n = await later(a);
  late.push((v: any) => x.push((n += v)));
  await wait();
  read.push(() => [x, n]);
}
late.forEach((f, i) => f(i));
console.log("module", JSON.stringify(read.map((f) => f())));
