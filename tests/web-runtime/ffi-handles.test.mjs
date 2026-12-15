// A page value the program holds can be read, called, written, converted,
// iterated and awaited, and is released once the program drops it.
import assert from "node:assert/strict";
import { describe, test } from "node:test";

import { compile, eachEngine, program, until, workspace } from "./harness.mjs";

const PRINTED = `read 1 1 20 3 d true
call 5 true 9 function object
new 3 1
write 7 true true false {"a":1,"list":[1,2]} 42
string [object Object] https://example.com/a [object Object] 10,20,30
json {"deep":"d"} {"wrap":{"deep":"d"},"n":1} [[10,20,30]]
destructure 5 function 6 6
iterate 60 a=1,b=2
global 1.2 http:
caught true boom
await string resolved
rejected true nope
thenable custom
all 1,2
main done
`;

function handleStubs() {
    class Point {
        constructor(x, y) { this.x = x; this.y = y; }
        sum() { return this.x + this.y; }
    }
    let state = 5;
    const later = (ms, value) => new Promise(resolve => setTimeout(() => resolve(value), ms));
    globalThis.__ffiImports = {
        host_object: () => ({
            x: 1,
            list: [10, 20, 30],
            nested: { deep: "d" },
            url: new URL("https://example.com/a"),
            map: new Map([["a", 1], ["b", 2]]),
            Point,
            add: (a, b) => a + b,
            self() { return this; },
            readZ() { return this.z; },
            describe() { return JSON.stringify(this.obj); },
            runCb(n) { return this.cb(n); },
            boom() { throw new TypeError("boom"); },
            fails: () => Promise.reject(new RangeError("nope")),
            thenable: () => ({ then(resolve) { resolve("custom"); } }),
        }),
        host_later: later,
        pageLib: { version: "1.2", useState: initial => [state, next => (state = next)], state: () => state },
    };
}

function releaseStubs() {
    window.finalized = 0;
    const registry = new FinalizationRegistry(() => window.finalized++);
    globalThis.__ffiImports = {
        host_item: i => {
            const item = { i };
            registry.register(item, i);
            return item;
        },
    };
}

describe("page values in the program", () => {
    const root = workspace();
    const handles = compile(root, program("ffi-handles.ts"));
    const release = compile(root, program("ffi-handle-release.ts"));

    eachEngine(({ open }) => {
        test("are read, called, written, converted, iterated and awaited", async t => {
            const csp = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'";
            const { page } = await open(t, handles, { init: handleStubs, csp });
            await until(page.printed, PRINTED);
            await page.locator('html[data-exit-code="0"]').waitFor({ state: "attached" });
        });

        test("are released once the program drops them", async t => {
            const { page } = await open(t, release, { init: releaseStubs });
            await until(page.printed, "looped 49995000 kept -1\n");
            // Only Chromium lets a test collect the page's garbage on demand.
            if (page.context().browser().browserType().name() !== "chromium") return;
            const session = await page.context().newCDPSession(page);
            const deadline = Date.now() + 10000;
            let finalized = 0;
            while (finalized < 9990 && Date.now() < deadline) {
                await session.send("HeapProfiler.collectGarbage");
                await new Promise(resolve => setTimeout(resolve, 50));
                finalized = await page.evaluate(() => window.finalized);
            }
            assert.ok(finalized >= 9990, "finalized " + finalized);
        });
    });
});
