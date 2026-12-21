// Drives the `declare function` imports of perry-host.js with the words a guest passes:
// signed i64 BigInts, NaN-boxed tags, and addresses and ids above 2^31.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

// The host starts the program when it loads; without JSPI that start fails at once,
// into this `process` and `console`.
const source = readFileSync(new URL("./perry-host.js", import.meta.url), "utf8")
    .replace("__PERRY_WASM_FILE__", '"none.wasm"');
const createFfiImports = new Function("WebAssembly", "process", "console", "document",
    source + "\nreturn createFfiImports;")(
    { Exception: WebAssembly.Exception, RuntimeError: WebAssembly.RuntimeError },
    {}, { error() {} }, undefined);

const HIGH = 2 ** 31 + 0x100;
const UNDEFINED = 0x7FFC000000000001n;
// What a Wasm i64 is in JavaScript.
const signed = word => BigInt.asIntN(64, word);
const unsigned = word => BigInt.asUintN(64, word);
const bits = value => {
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, value);
    return view.getBigUint64(0);
};

function guest() {
    // Larger than 2 GiB, so text, a tape and a lent string can sit above 2^31.
    const memory = { buffer: new ArrayBuffer(HIGH + 0x1000) };
    const bytes = new Uint8Array(memory.buffer);
    const texts = new Map(), tapes = new Map(), objects = new Map();
    let next = HIGH, lent = "", reserved = [0, 0], nextId = 0x80000000;
    const put = data => {
        const address = next;
        bytes.set(data, address);
        next += data.length;
        return address;
    };
    const exports = {
        memory,
        thrown: [],
        lent: () => lent,
        text(word, value) {
            const data = new TextEncoder().encode(value);
            texts.set(unsigned(word), signed(BigInt(put(data)) << 32n | BigInt(data.length)));
        },
        tape: (word, data) => tapes.set(unsigned(word), signed(BigInt(put(data)) << 32n)),
        collect: id => objects.delete(id),
        perry_web_ffi_text: word => texts.get(unsigned(word)),
        perry_web_ffi_tape: word => tapes.get(unsigned(word)) ?? 0n,
        perry_web_ffi_page_id(word) {
            const id = Number(unsigned(word) & 0xFFFFFFFFn);
            return objects.has(id) ? id | 0 : 0;
        },
        perry_web_ffi_page_new() {
            const id = ++nextId;
            objects.set(id, 0x7FFD000000000000n | BigInt(id));
            return objects.get(id);
        },
        perry_web_ffi_page_object: id => objects.get(id) ?? UNDEFINED,
        perry_web_ffi_reserve(length) {
            reserved = [next, length];
            next += length;
            return reserved[0] | 0;
        },
        perry_web_ffi_string() {
            lent = new TextDecoder().decode(bytes.subarray(reserved[0], reserved[0] + reserved[1]));
            return 0x7FFF000000000000n | BigInt(lent.length);
        },
        perry_web_ffi_throw: (kind, word) => exports.thrown.push([kind, unsigned(word), lent]),
    };
    return exports;
}

function host() {
    const g = guest(), seen = [];
    globalThis.__ffiImports = { host_echo: value => (seen.push(value), value) };
    const { ffi } = createFfiImports(["host_echo"], [], () => g, {}, { ended: false });
    const echo = word => unsigned(ffi.host_echo(signed(word)));
    return { g, seen, echo, ffi };
}

test("doubles cross both ways, including those with the high bit set", () => {
    const { seen, echo } = host();
    for (const value of [0, -0, 1.5, -1.5, Infinity, -Infinity, Number.MIN_VALUE, -Number.MAX_VALUE, 2 ** 53, -(2 ** 31)]) {
        assert.equal(echo(bits(value)), bits(value), String(value));
        assert.ok(Object.is(seen.pop(), value), String(value));
    }
    assert.equal(bits(-0), 0x8000000000000000n);
});

test("a NaN that is no tag reads as NaN and returns as the canonical NaN", () => {
    const { seen, echo } = host();
    for (const word of [0x7FF8000000000000n, 0xFFF8000000000000n, 0xFFFC000000000001n, 0xFFFF0000DEADBEEFn]) {
        assert.equal(echo(word), 0x7FF8000000000000n, word.toString(16));
        assert.ok(Number.isNaN(seen.pop()), word.toString(16));
    }
});

test("the boxed constants and int32s read by their tag", () => {
    const { seen, echo } = host();
    for (const [word, value] of [[0x7FFC000000000001n, undefined], [0x7FFC000000000002n, null],
        [0x7FFC000000000003n, false], [0x7FFC000000000004n, true]]) {
        assert.equal(echo(word), word);
        assert.equal(seen.pop(), value);
    }
    for (const [word, value] of [[0x7FFE00000000002An, 42], [0x7FFE0000FFFFFFFFn, -1], [0x7FFE000080000000n, -(2 ** 31)]]) {
        assert.equal(echo(word), bits(value));
        assert.equal(seen.pop(), value);
    }
});

test("strings are read from and lent to addresses above 2^31", () => {
    const { g, seen, echo } = host();
    for (const word of [0x7FFF000000000001n, 0x7FF9000000000002n]) {
        const value = `text ${word & 0xFn} ✓`;
        g.text(word, value);
        assert.equal(echo(word), 0x7FFF000000000000n | BigInt(value.length));
        assert.equal(seen.pop(), value);
        assert.equal(g.lent(), value);
    }
});

test("a page object keeps its id above 2^31 and its identity", () => {
    const g = guest(), sound = { name: "beep" };
    globalThis.__ffiImports = { host_make: () => sound, host_same: value => value === sound };
    const { ffi } = createFfiImports(["host_make", "host_same"], [], () => g, {}, { ended: false });
    const word = unsigned(ffi.host_make());
    assert.equal(word, 0x7FFD000080000001n);
    assert.equal(unsigned(ffi.host_same(signed(word))), 0x7FFC000000000004n);
    assert.equal(unsigned(ffi.host_make()), word);
    g.collect(0x80000001);
    assert.equal(unsigned(ffi.host_make()), 0x7FFD000080000002n);
});

test("a tape above 2^31 reads as its object", () => {
    const { g, seen, echo } = host();
    const word = 0x7FFD00000000ABCDn, key = new TextEncoder().encode("k"), value = new TextEncoder().encode("v");
    g.tape(word, [7, 2, 0, 0, 0, 1, 0, 0, 0, ...key, 4, 1, 0, 0, 0, ...value, 1, 0, 0, 0, 0x74, 2]);
    echo(word);
    assert.deepEqual(seen.pop(), { k: "v", t: true });
});

test("a bigint word is refused as a TypeError the program can catch", () => {
    const { g, seen, ffi } = host();
    assert.equal(ffi.host_echo(signed(0x7FFA000000000001n)), undefined);
    assert.equal(seen.length, 0);
    assert.deepEqual(g.thrown.map(([kind, , message]) => [kind, message]),
        [[1, "web-runtime: a declare function cannot take a bigint"]]);
});
