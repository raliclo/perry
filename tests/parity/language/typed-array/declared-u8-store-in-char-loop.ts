// Stores into a binding declared Uint8Array inside a loop that reads a
// string with charCodeAt: the loop may keep the array's length and elements
// at hand, so everything that changes either one must still be seen.
const hex = (a: ArrayLike<number>, n = a.length) =>
  Array.from({ length: Math.min(n, a.length) }, (_, i) => a[i].toString(16)).join(" ");
const show = (name: string, f: () => unknown) => {
  try {
    console.log(name, f());
  } catch (e) {
    console.log(name, "threw", (e as Error).name);
  }
};

const VIEW = new Uint8Array(new ArrayBuffer(32), 8, 16);
let HEAP: Uint8Array = new Uint8Array(new ArrayBuffer(16));

function encode(s: string, at: number): number {
  let p = at;
  for (let i = 0; i < s.length; i++) {
    const c = s.charCodeAt(i);
    if (c < 0x80) VIEW[p++] = c;
    else if (c < 0x800) {
      VIEW[p++] = 0xc0 | (c >> 6);
      VIEW[p++] = 0x80 | (c & 63);
    } else {
      VIEW[p++] = 0xe0 | (c >> 12);
      VIEW[p++] = 0x80 | ((c >> 6) & 63);
      VIEW[p++] = 0x80 | (c & 63);
    }
  }
  return p;
}
show("offset view", () => [encode("aé–z", 0), hex(VIEW), hex(new Uint8Array(VIEW.buffer))]);
show("past the end", () => [encode("0123456789abcdefghij", 10), hex(VIEW)]);
show("negative start", () => [encode("xyz", -2), hex(VIEW), Object.keys(VIEW).length]);
show("fraction", () => [encode("xyz", 0.5), hex(VIEW), Object.keys(VIEW).length]);
show("NaN start", () => [encode("xyz", NaN), hex(VIEW)]);
show("empty", () => encode("", 3));

function copy(s: string, on: (i: number) => void): string {
  for (let i = 0; i < s.length; i++) {
    const c = s.charCodeAt(i);
    HEAP[i] = c;
    if (c === 0x21) on(i);
  }
  return hex(HEAP, 8);
}
const fresh = () => (HEAP = new Uint8Array(new ArrayBuffer(16)));
show("replaced", () => {
  const old = fresh();
  return [copy("ab!cd", () => (HEAP = new Uint8Array(new ArrayBuffer(16)))), hex(old, 8)];
});
show("replaced by an owner", () => {
  const old = fresh();
  return [copy("ab!cd", () => (HEAP = new Uint8Array(4))), hex(old, 8)];
});
show("detached", () => {
  const old = fresh();
  const out = copy("ab!cd", () => structuredClone(old.buffer, { transfer: [old.buffer as ArrayBuffer] }));
  return [out, old.length];
});
show("shrunk and grown", () => {
  const buffer = new (ArrayBuffer as any)(16, { maxByteLength: 32 });
  HEAP = new Uint8Array(buffer);
  let step = 0;
  const out = copy("ab!cd!ef", () => (buffer as any).resize(step++ === 0 ? 4 : 32));
  return [out, HEAP.length];
});
show("shared", () => {
  HEAP = new Uint8Array(new SharedArrayBuffer(16));
  return copy("shared", () => {});
});
show("a Buffer", () => {
  HEAP = Buffer.alloc(16);
  return copy("buffer", () => {});
});
show("a subarray", () => {
  const whole = new Uint8Array(24);
  HEAP = whole.subarray(4, 12);
  return [copy("subarrays!!", () => {}), hex(whole)];
});
show("clamped", () => {
  HEAP = new Uint8ClampedArray(8) as any;
  return copy("Aé–", () => {});
});
show("an array", () => {
  HEAP = [] as any;
  return copy("array", () => {}) + (HEAP as any).length;
});
show("a proxy", () => {
  const seen: string[] = [];
  HEAP = new Proxy({}, { set: (_, k, v) => (seen.push(String(k) + v), true) }) as any;
  for (let i = 0, s = "pr"; i < s.length; i++) HEAP[i] = s.charCodeAt(i);
  return seen.join();
});
show("undefined", () => {
  HEAP = undefined as any;
  return copy("x", () => {});
});

function values(list: any[]): string {
  const out: unknown[] = [];
  const s = "0123456789";
  for (let i = 0; i < list.length; i++) {
    if (s.charCodeAt(i) > 0) out.push((HEAP[i] = list[i]));
  }
  return out.map((v) => typeof v + ":" + (typeof v === "object" ? "o" : String(v))).join() + " | " + hex(HEAP, 10);
}
show("values", () => (fresh(), values([300, -1, 1.9, NaN, 2 ** 32 + 5, "7", true, null, undefined, Infinity])));
show("a value that replaces the array", () => {
  const old = fresh();
  const line = values([1, 2, { valueOf: () => ((HEAP = new Uint8Array(new ArrayBuffer(16))), 9) }, 4, 5]);
  return [line, hex(old, 6)];
});
show("a BigInt value", () => (fresh(), values([1, 2n])));

function param(a: Uint8Array, s: string): string {
  for (let i = 0; i < s.length; i++) a[i] = s.charCodeAt(i);
  return hex(a, 6);
}
show("parameter", () => [param(new Uint8Array(new ArrayBuffer(6)), "param"), param([1] as any, "ab")]);
show("no string", () => {
  fresh();
  let n = 0;
  const odd: any = {
    length: 4,
    charCodeAt: (i: number) => (n++ === 1 && (HEAP = new Uint8Array(new ArrayBuffer(16))), 65 + i),
  };
  return copy(odd, () => {});
});
