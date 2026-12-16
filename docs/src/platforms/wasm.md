# WebAssembly / Web

Perry compiles TypeScript apps to **WebAssembly** for the browser with `--target web`. The output is a page directory: `index.html`, `perry-host.js` and the program's `.wasm` module, which runs on Perry's Rust runtime. `web-runtime` and `wasm` are older names of `web`; they still work and print a warning.

A page needs WebAssembly JavaScript Promise Integration (JSPI): Chrome or Edge 137, Firefox 153, Safari 27 or later. An older browser (Safari 26 and iOS 26 included) shows a message that names these versions and runs nothing.

`--target web-legacy` is the previous backend (`perry-codegen-wasm`): one self-contained HTML file with the module and a JavaScript bridge embedded. It prints a deprecation warning and goes away in the next release. The sections below say where they describe it.

## Building

```bash
# A page directory: -o names the directory (default: dist)
perry app.ts -o dist --target web

# A standalone module for another host, not a page
perry app.ts -o app.wasm --target wasi --wasi-preview 1

# The previous raw module, for this release only
perry app.ts -o app.wasm --target web-legacy
```

`-o app.html` and `-o app.wasm` with `--target web` are refused before anything is compiled, and so is an existing file at the `-o` path. Serve the directory over HTTP or run `perry run web app.ts`.

`--target web-legacy` writes a single `.html` file containing a base64-embedded WASM binary, the `wasm_runtime.js` bridge, and a `bootPerryWasm()` call that instantiates the module.

> **Note**: Apps that use `fetch()` or other web platform APIs that depend on a real origin must be served over HTTP (file:// URLs run into CORS / "Failed to fetch" errors). Any local static server works:
> ```bash
> python3 -m http.server 8765 --directory dist
> open http://localhost:8765/
> ```

## Split layout (`--target web-legacy`)

`--web-layout split` writes the same page as five files, for a site that wants
browsers to cache the bulky parts and a Content-Security-Policy without
`'unsafe-inline'`:

```bash
perry app.ts -o dist/app --target web-legacy --web-layout split
```

| File | Contents |
|------|----------|
| `perry-runtime.<hash>.css` | The page's base rules, which the single-file page holds in an inline `<style>` |
| `perry-runtime.<hash>.js` | The bridge and its boot functions. Identical for every app built by the same compiler with the same `--minify` setting |
| `<stem>.<hash>.js` | The app's async function bodies, its FFI import list and the boot call |
| `<stem>.<hash>.wasm` | The raw module |
| `<stem>.html` | The page: the same head and `#perry-root`, with a `<link>` to the stylesheet and a `<script src>` for each of the two scripts, runtime first. No inline script or style |

`<hash>` is the first 12 hex digits of the SHA-256 of that file's bytes, and
`<stem>` is the last component of `-o` (an extension such as `.html` is
dropped). When `-o` names an existing directory, or ends in `/`, the files go
into it and the stem is the input file's name. Old hashed files in the output
directory are left in place.

The two `perry-runtime` files are identical for every app built by the same
compiler (the script also per `--minify` setting). The split runtime adds its
CSS reset as a constructed stylesheet (`document.adoptedStyleSheets`) rather
than a `<style>` element, so `style-src` needs no `'unsafe-inline'` either.

The page loads the module by URL, resolved against the app script's own URL,
with `WebAssembly.instantiateStreaming`; a server that does not send
`Content-Type: application/wasm` still works, through a plain download. Serve
the hashed files with `Cache-Control: public, max-age=31536000, immutable` and
the `.html` with `no-cache`. The page runs under

```
Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'
```

The split page needs an `http(s)` origin: Chrome does not `fetch()` from
`file:` URLs.

In the split runtime, `bootPerryWasmFrom(source, ffiImports)` takes a URL (or
URL string), a `fetch` `Response`, or the module's bytes; `bootPerryWasm` still
takes base64. `window.__perryWasmB64` is defined on demand from the downloaded
bytes, so the [Web Worker](#web-worker-threading) pool starts the same way in
both layouts.

## JavaScript libraries (`--target web-legacy`)

A program can drive a JavaScript library the page loads, such as three.js, GSAP
or reveal.js, by declaring its global (`declare const gsap: any;`) and naming
the file at compile time:

```bash
perry main.ts -o dist/app --target web-legacy --web-layout split \
  --web-css reveal.css --web-script reveal.js --web-module THREE=./three.module.js
```

| Flag | What the page does |
|------|--------------------|
| `--web-css <URL>` | `<link rel="stylesheet">` in the head, after Perry's own stylesheet. The runtime adds its CSS reset (`*, *::before, *::after { margin: 0; padding: 0; box-sizing: border-box }` and a few element rules) at boot, after these; a library rule more specific than that wins |
| `--web-script <URL>` | `<script src>` in the head, before Perry's scripts. Classic scripts run in document order, so the library's globals exist when the program starts |
| `--web-module [NAME=]URL` | The boot `import()`s the module, one after another in the order given, before it starts the program. With `NAME=`, the namespace becomes `globalThis.NAME`; without it, the module runs for its side effects |

Each flag repeats. The URLs are written as given and resolve against the page.
The order is: stylesheets, then every `--web-script`, then Perry's runtime and
app scripts, then every `--web-module` import, then the program. A module goes
through `import()` rather than a `<script type="module">` tag because module
scripts run only after every classic script, after the boot has already started;
awaiting the import keeps "the library is loaded" a precondition of the program
in both layouts.

The flags work in both layouts. In the split layout the page stays free of
inline code: the scripts are `<script src>` and the imports run from the app
script, so `script-src 'self'` covers a library served from the same origin. A
library from another origin needs that origin in `script-src` (and `style-src`
for its CSS). Some libraries add inline styles of their own at run time, which
`style-src 'self'` refuses; the page's CSP then needs `'unsafe-inline'` in
`style-src`, or the library's own option to avoid them.

Perry lays widgets out with flexbox inside `#perry-root`, so an element a
library expects to own the whole page needs a size from its CSS.

## How It Works (`--target web-legacy`)

The `perry-codegen-wasm` crate compiles HIR directly to WASM bytecode using `wasm-encoder`. The output WASM:

- Imports ~280 host functions under the `rt` namespace (string ops, math, console, JSON, classes, closures, promises, fetch, etc.)
- Imports user-declared FFI functions under the `ffi` namespace
- Exports `_start`, `memory`, `__indirect_function_table`, and every user function as `__wasm_func_<idx>` (so async function bodies compiled to JS can call back into WASM)

The NaN-boxing scheme matches the native `perry-runtime` — f64 values with STRING_TAG/POINTER_TAG/INT32_TAG — so the same value representation is used across native and WASM targets. The JS bridge wraps every host import with bit-level reinterpretation so f64 NaN-boxed values pass through the BigInt-based JS↔WASM i64 boundary intact (BigInt(NaN) would otherwise throw).

## Supported Features (`--target web-legacy`)

- **Full TypeScript language**: classes (with constructors, methods, getters/setters, inheritance, fields), async/await, closures (with captures), generators, destructuring, template literals, generics, enums, try/catch/finally
- **Module system**: cross-module imports, top-level `const`/`let` (promoted to WASM globals), circular imports
- **Standard library**: String/Array/Object methods, Map/Set, JSON, Date, RegExp, Math, Error, URL/URLSearchParams, Buffer, Promise (with `.then`/`.catch`/`.allSettled`/`.race`/`.any`/`.all`)
- **Async**: `async`/`await` (compiled to JS Promises), `setTimeout`/`setInterval`, `fetch()` with full request options (method, headers, body)
- **Threading**: `perry/thread` `parallelMap`/`parallelFilter`/`spawn` via Web Worker pool with one WASM instance per worker (see [Threading](../threading/overview.md))
- **DOM-based UI**: the `perry/ui` widgets (`VStack`, `HStack`, `ZStack`, `Text`, `Button`, `TextField`, `Toggle`, `Slider`, `ScrollView`, `Picker`, `Image`, `Canvas`, `Form`, `Section`, `NavigationStack`, `Table`, `LazyVStack`, `TextArea`, etc.) maps to a DOM element with flexbox layout. State bindings (`bindText`/`bindSlider`/`bindToggle`/`bindForEach`/...) work via reactive subscribers.
- **System APIs**: `localStorage`-backed preferences/keychain, dark mode detection (`prefers-color-scheme`), Web Notifications, clipboard, file open/save dialogs, File System Access API, Web Audio capture
- **FFI**: `declare function` declarations become WASM imports under the `ffi` namespace; one the host does not provide calls the page global of that name
- **Compile-time i18n**: `perry/i18n` `t()` calls work the same as native targets

Array `splice(start, deleteCount, ...items)` evaluates its arguments left to right
before changing the array, inserts every supplied item, and returns the removed
elements. With no insertion items, it only deletes; omitting `deleteCount`
deletes from `start` to the end.

## The page on `--target web`

`--brotli` writes a Brotli copy beside each file of the page; see
[precompressed output](../cli/flags.md#precompressed-output) for its cost and the
headers a static host must send.

In a browser, `perry-host.js` answers from the page:

- `fetch` is the page's `fetch`, so CORS, cookies, TLS and forbidden headers are
  the browser's. Timers and UI callbacks keep running while a request is
  pending. A `redirect: "manual"` response is opaque (status 0), and the body is
  buffered for a slow reader instead of pausing the request.
- Local time follows the browser's time zone. `navigator.language` and the
  default `Intl` locale follow the browser's language; `toLocaleString` without
  a locale argument still formats as `en-US`.
- `console.*`, `process.stdout` and `process.stderr` write to devtools, not to
  the page. A line is shown once its newline is written, or at exit.
- `localStorage` is the origin's `localStorage`. `sessionStorage` lasts for one
  load.

A `perry/ui` program fills the window, and the document does not scroll. The
page's own CSS can change that, for an app inside a longer document:

```css
html, body { height: auto; overflow: visible; }
#perry-root { overflow: visible; }
```

The styles of `perry/ui` work under `style-src 'self'`; `script-src` needs
`'self' 'wasm-unsafe-eval'`.

`perry/system` behaves as on `--target web-legacy`. `openURL`, `isDarkMode`,
`getDeviceIdiom`, `hapticPlay`, `shareUrl` and `notificationSend` use the
browser's APIs. `preferencesSet` stores the string form of the value in
`localStorage`, `preferencesGet` returns that string or `""`, and the keychain
functions use the same storage under a `__pk_` prefix: **it is not encrypted**.
The other notification and audio functions, `getLocale`, `getDeviceModel` and
`getAppIcon` link and do nothing.

`Math.exp` gives x86-64 Node's result on every host. Node on arm64 differs in
the last bit for about 1 in 4000 inputs, because V8 fuses a multiply-add there
and WebAssembly's baseline has no such instruction, so
`test_gap_math_exp_node_exact` differs on an arm64 host.

A failed `fetch` in a page is `TypeError: fetch failed` with `cause.code`
`ERR_WEB_FETCH`: a browser does not say why it failed. An http(s) request Node
refuses to build (credentials in the URL, a forbidden method, a blocked port) is
refused as Node refuses it, before the page sees it; any other URL is the
browser's to answer. A page is not a terminal,
so `process.stdout.isTTY` is unset and `console.clear()` writes nothing.

Under Node and Wasmtime there is no page: output goes to stdio, `localStorage` is
in memory and `perry/system` sees no page. Under Node `fetch` is Node's own for
http, https, data and blob URLs, with its system error codes, and any other scheme
is refused as in Node; standard streams are terminals only when Node says so,
local time follows Node's time zone, and `process.env` holds `TZ` only when the
host set it. Under Wasmtime `fetch` rejects and local time is UTC.

## Stack depth on `--target web`

Recursion is bounded by the browser's engine stack, which a page cannot
enlarge. Past it the program ends with `RangeError: Maximum call stack size
exceeded` in the console. Unlike Node and native builds, **`try`/`catch` cannot
catch it**: the engine does not let WebAssembly handle its own stack overflow.

Depths reached before the error, with a minimal function; larger functions
reach less:

| Recursion through | Chromium | WebKit |
|-------------------|----------|--------|
| a direct call | 8600 | 5700 |
| `every`, `some`, `forEach`, `map`, `reduce` with a function or arrow written at the call | 2800 – 4000 | 2600 – 2900 |
| `map` or `reduce` with a named function, or another array method such as `filter` | 950 – 1050 | 850 – 1000 |

## Filesystem on `--target web`

The [`web`](../cli/flags.md#the-web-target) target
serves `node:fs` from its `perry-host.js`. In a browser, and under Node by
default, files live in memory: the tree starts with `/` and an empty `/tmp`, the
working directory is `/`, and everything is gone when the program exits.

Under Node, `PERRY_WEB_PREOPEN` lists the host directories the program may use,
separated by `:`. Nothing else on the host is reachable.

```sh
PERRY_WEB_PREOPEN="$PWD:/tmp" node dist/perry-host.js
```

Each entry must be an existing directory, or the host exits naming it. Each
directory appears to the program at the same absolute path. The working
directory is the shell's when a listed directory contains it, and `/` otherwise.
The directories above a listed one exist for `stat` and `realpath`, but cannot be
listed or changed.
The host refuses a path that leaves the listed directories through `..`, an
absolute path or a symlink, and refuses to hard link a symlink. A program can
create a symlink only if its target has no `..`, is relative or inside a listed
directory, and does not pass through a link that leads out. Renaming does not
re-check links that were already on the host: one that uses `..` can then point
outside, although the program still cannot follow it. The host also cannot
defend against another process that rewrites a listed directory while the
program runs, because Node has no `openat`.

Preview 1 has no file modes or ownership, so `chmod`, `chown` and mode bits in
`stat` do not behave as they do natively. `PERRY_WEB_PREOPEN` is not supported on
Windows. There are no threads, so `fs.watch` and `fs/promises` `watch` poll the
tree from a timer, at most every 25 ms and less often for a large tree; `--target
wasi` with either `--wasi-preview` does the same.

## UI Mapping

Perry widgets map to HTML elements:

| Perry Widget | HTML Element |
|-------------|-------------|
| `Text` | `<span>` |
| `Button` | `<button>` |
| `TextField` | `<input type="text">` (`textfieldSetInputType` sets `tel`, `email`, `number`, `url` or `search`) |
| `SecureField` | `<input type="password">` |
| `Toggle` | `<input type="checkbox">` |
| `RadioGroup` | `<fieldset role="radiogroup">` of `<input type="radio">` |
| `Slider` | `<input type="range">` |
| `Picker` | `<select>` |
| `DatePicker` | `<input type="date">` |
| `ProgressView` | `<progress>` |
| `Image` / `ImageFile` | `<img>` |
| `VStack` | `<div>` (flexbox column) |
| `HStack` | `<div>` (flexbox row) |
| `ZStack` | `<div>` (position: relative + absolute children) |
| `ScrollView` | `<div>` (overflow: auto) |
| `Disclosure` | `<details>` with a `<summary>` |
| `Canvas` | `<canvas>` (2D context) |
| `Table` | `<table>` |
| `Divider` | `<hr>` |
| `Spacer` | `<div>` (flex: 1) |
| `Label` | `<label for>` bound to its field |

### Symbols

Browsers have no system symbol set, so `ImageSymbol("star.fill")` draws `symbols/star.fill.svg`,
resolved against the page URL, as a mask over the widget's colour: `imageSetTint` colours it like
a native symbol image, and `widgetSetWidth` / `widgetSetHeight` size it (1em by default). The app
ships one SVG per symbol name it uses, typically from an openly licensed icon set; Apple's SF
Symbols may not be redistributed. A name without a file leaves the space empty.

### DOM interop

A JavaScript library the page loads, such as three.js, GSAP or reveal.js, meets
the widget tree through the DOM:

| Function | Web | Native targets |
|----------|-----|----------------|
| `widgetSetClass(w, name)` | Sets the element's `className` | No-op |
| `widgetSetId(w, id)` | Sets the element's `id` | No-op |
| `widgetElement(w)` | The widget's element, e.g. the `<canvas>` of a `Canvas` | `undefined` |
| `HostView(elementOrTag)` | A widget whose element is the given element, or a new element with that tag name, mounted where the widget is added | `undefined` |

```typescript,no-test
import { App, Canvas, VStack, widgetElement } from "perry/ui";
declare const THREE: any;

const view = Canvas(320, 240);
const renderer = new THREE.WebGLRenderer({ canvas: widgetElement(view) });
App({ title: "cube", width: 320, height: 240, body: VStack(0, [view]) });
```

Perry lays widgets out with flexbox inside `#perry-root`, so an element a
library expects to own the whole page (reveal.js's `.reveal`) needs a size from
the widget (`widgetSetWidth`/`widgetSetHeight`) or from its CSS. `examples/web-libs/`
has a three.js, a GSAP and a reveal.js app, each beside the same page written in
plain JavaScript.

## FFI Support

The WASM target supports external FFI functions declared with `declare function`. They become WASM imports under the `"ffi"` namespace:

```typescript
{{#include ../../examples/platforms/wasm_snippets.ts:ffi-declares}}
```

Provide them when instantiating:

```javascript
// Via __ffiImports global (set before boot)
globalThis.__ffiImports = { bloom_init_window: ..., bloom_draw_rect: ... };

// Or via bootPerryWasm second argument
await bootPerryWasm(wasmBase64, { bloom_init_window: ..., bloom_draw_rect: ... });
```

With `--web-layout split` the generated app script makes the boot call, so set
`globalThis.__ffiImports` in a script that runs before it.

**Page globals, then auto-stub, for missing imports.** A `declare function` the host doesn't provide in `__ffiImports` calls the page global of that name when one exists: each call reads `globalThis[name]` and calls it with an undefined `this`, so a script the page loads (or code that assigns the global before the call) supplies it. While `globalThis[name]` is not a function, the call is a no-op that returns `undefined`. This means apps that use native libraries (e.g. Hone Editor's 56 `hone_editor_*` functions) can still instantiate and run in the browser even without the native bindings — the relevant features are simply no-ops.

### `declare function` on `--target web`

A `declare function` becomes a WebAssembly import named `ffi.<name>`, which
`perry-host.js` resolves on each call from the global `__ffiImports`. Set it before the
host module runs, for example from a classic script in your own page:

```html
<script>
  globalThis.__ffiImports = { bloom_init_window: (w, h, title, fullscreen) => { /* ... */ } };
</script>
<script type="module" src="./perry-host.js"></script>
```

The names the compiler implements itself are not imports: `gc()` collects and the
timer functions work, as in a native build.

Calling a function the object does not provide throws a `TypeError`, as a native build
needs every symbol to link; `--target web-legacy` stubs it instead. The compiler prints one warning per
name the page must provide, with the file and line of its declaration, so a misspelled
name shows at build time; `perry --quiet compile …` silences it. The program can `catch` it,
and whatever a function of the page throws. A call passes the arguments the program
writes, whatever the declaration lists. There is no `bootPerryWasm`: the host starts itself.

| Value | Perry to page | Page to Perry |
| --- | --- | --- |
| number, boolean, `null`, `undefined`, string | the same value | the same value |
| object or array made by the program | a copy, as `JSON.parse(JSON.stringify(value))`, except that functions stay | |
| function of the program, alone or in an object or array | a JavaScript function that calls it | the program's own function |
| any other JavaScript object or function | | a page value (below); passing it back gives the page the same object |

Unlike `--target web-legacy`, the page cannot change the program's objects, and a `bigint` throws a
`TypeError`. A `: void` function returns `undefined`. Names starting with `js_` or `perry_` and
`perry.nativeLibrary` symbols are linked, not imported, and only calls in the declaring module
reach the page.

#### Page values

A page object or function the program receives, from a `declare function`, a property
read or a call into the program, is a page value: the program uses it as JavaScript
code uses the object, and each operation runs on the page. What an operation returns
crosses as a `declare function`'s return value does, so a nested object is another page
value and a page function is callable.

| In the program | On the page |
| --- | --- |
| `h.x`, `h[k]`, `h[0]`, `h.length` | the same read |
| `h.m(a)`, `f(a)`, `new H(a)` | the same call, with `h` as `this`; the arguments cross as a `declare function`'s do |
| `h.x = v`, `delete h.x`, `k in h`, `typeof h` | the same; a program object stored on the page is a copy |
| `String(h)`, `` `${h}` ``, `"" + h` | `String(h)` |
| `JSON.stringify(h)`, also nested in a program value | the page's JSON of `h` |
| `for (const v of h)`, `const [a, b] = h` | the page's iterator of `h` |
| `await h`, `Promise.all([h])` | waits for the page promise while the program's timers keep running; a rejection arrives as the error a call would throw |

A page value compares equal to itself (`===`), as the host gives one object one id.

A `declare const` (also `let` or `var`) in a compiled module names a page global: the
first read asks `__ffiImports[name]`, then `globalThis[name]`, and keeps the answer on
the program's global object. A program with neither such a declaration nor a
`declare function` links without the page imports, so it also runs under Wasmtime. A
page module can therefore hand an ES module to the program without putting it on
`globalThis`:

```html
<script type="module">
  import * as React from "./react.mjs";
  globalThis.__ffiImports = { React };
</script>
<script type="module" src="./perry-host.js"></script>
```

```typescript
declare const React: any;
const [count, setCount] = React.useState(0);
```

`typeof React` before its first read is `"undefined"`.

The host releases a page value once the program can no longer reach it: each full
collection reports the ids its trace reached, and the host drops the others that existed
when the trace began. Holding many page values requests a full collection, so the
table stays within about twice the number the program holds.

#### Program functions on the page

The page calls a function of the program like any other: `items.map(fn)`,
`button.addEventListener("click", fn)`, `setTimeout(fn)`. Its `this` and arguments
cross to the program as a page function's return value does, and its result crosses
back as the program's values cross to the page. `length` is the declared
parameter count. One closure is one function: handing the same closure out
twice gives the page the same function, so `removeEventListener` works, and the page
passing it back gives the program its own closure.

An `Error` the function throws reaches the page as a new error of the same class
(`TypeError`, `RangeError`, ...) with the same `name` and `message`; any other value it
throws is thrown as that value. An error from a page function the program called and
did not catch therefore reaches the page with its class and message.

The page can call at any time, and always gets the result at once: during a
`declare function` call the program made, from the page's own events and timers, and
while the program waits in a top-level `await` or a clipboard read. Promise reactions,
timers and other work the function schedules run on the program's next turn, which the
call requests.

The function itself must return without waiting in the host: `clipboardRead()`,
`loadImage()` or `Bun.sleepSync()` inside it ends the program with an error. Call them
from a `setTimeout` instead. An `async` function may be passed, but the page gets no
result from it: a promise of the program crosses as a copy, like any object.

Once a function has crossed, the page drives the event loop, as for `perry/ui`. The
program outlives its main body while the page holds its functions: it reports
`process.exitCode` each time the loop goes idle, and `beforeExit` and `exit` listeners do
not run. `process.exit()` in a function the page calls ends the
program with that status, even when the page catches what the call throws.

The program keeps each closure alive while the page can reach the function. When the
page's garbage collector frees it, a `FinalizationRegistry` releases the closure; there
is nothing to release by hand. Page objects passed to a program function are page
values, released as above.

## Module-Level Constants

Top-level `const`/`let` declarations are promoted to dedicated WASM globals so functions in the same module can read them, and so two modules' identical `LocalId`s don't collide:

```typescript
{{#include ../../examples/platforms/wasm_snippets.ts:module-const}}
```

Both `CHIRP_URL` and `API_KEY` become WASM globals indexed by `(module_idx, LocalId)`. Reading them from `trackEvent` emits a `global.get` instead of trying to look up a function-local that doesn't exist.

## JavaScript Runtime Bridge

The bridge (`wasm_runtime.js`) is embedded in the HTML and provides ~280 imports across:

- **NaN-boxing helpers**: `f64ToU64` / `u64ToF64` / `nanboxString` / `nanboxPointer` / `toJsValue` / `fromJsValue`
- **String table**: dynamic JS string array indexed by string ID
- **Handle store**: maps integer handle IDs to JS objects, arrays, closures, promises, DOM elements
- **Handle collection**: once the handle store or the string table has grown past a threshold, a macrotask drops every handle and every non-literal string no raw ID can still name. The roots are every NaN-boxed WASM global (all exported as `__wasm_global_<idx>`), the captures of every live closure, the pending exception, and IDs pinned because foreign code received them (`__perryFromJsValue`, `__perryJsValueToBits`, `__rawBigint` FFI arguments). Containers hold JS values rather than IDs, so a value reachable from JS survives and is boxed again under a fresh ID. Handle IDs are never reused. A dropped string's ID is reused for a later string, which keeps the table dense (a sparse array becomes a slow dictionary in V8). String literals, whose IDs the module embeds, are never dropped. Each collection waits until as much has been allocated again as the previous one kept, so its cost per allocation stays constant. No collection runs while a WASM call or an async body (compiled to JS, whose NaN-boxed locals the collector cannot see) is still in progress, so a program that keeps an async function suspended indefinitely never collects.
- **Core ops**: console, math, JSON, JSON.parse/stringify, Date, RegExp, URL, Map, Set, Buffer, fetch
- **Closure dispatch**: indirect function table + capture array, with `closure_call_0/1/2/3/spread`
- **Class dispatch**: `class_new`, `class_call_method`, `class_get_field`, `class_set_field`, parent table for inheritance
- **DOM widgets**: the `perry_ui_*` functions for the legacy backend's widgets
- **Async functions**: compiled to JS function bodies and merged into the import object as `__async_<name>`

All host imports are wrapped via `wrapImportsForI64()` so they automatically reinterpret BigInt args (from WASM i64 params) into f64 internally and reinterpret Number returns back into BigInt. Without this wrapping, every NaN-valued f64 return would crash with "Cannot convert NaN to a BigInt".

## Web Worker Threading

`perry/thread` works in the browser via a Web Worker pool:

```typescript
{{#include ../../examples/platforms/wasm_snippets.ts:web-worker-thread}}
```

Each worker instantiates its own WASM module with the same bytecode and bridge. Values cross between the main thread and workers via structured-clone serialization. See [Threading](../threading/overview.md).

## Prerendering

A Perry page ships an empty `<div id="perry-root"></div>` and builds every
element after the WASM boots, so a crawler that runs no script, or a reader on
a slow connection, sees a blank page until then. `perry-web-prerender`, which
the `@perryts/perry` npm package installs, renders the page in headless Chrome
and writes the rendered root into the HTML as
`<div id="perry-root" data-perry-prerendered>…</div>`.

```bash
perry app.ts -o app --target web
perry-web-prerender app.html --out app.prerendered.html
```

| Option | Meaning |
|--------|---------|
| `--out <file>` | Where to write the prerendered page |
| `--in-place` | Overwrite the input page instead; one of the two is required |
| `--url <url>` | Render this address, for example a served copy of the page or a route other than `/`; the snapshot still goes into the given HTML |
| `--chrome <exe>` | The browser; otherwise the `CHROME` environment variable or an installed Chrome or Chromium |
| `--timeout <seconds>` | How long the browser may take before it is killed (default 60) |

A page that is already prerendered is refused.

### What the snapshot holds

The snapshot is what the page rendered at the moment it was taken. Content that
arrives later or differs per visitor is not in it, in particular what the app
loads with `fetch()` after the page was built. Form values the program sets are
DOM properties, so they are not in the snapshot either; they appear at boot.

Link previews (chat apps, social networks) read the `og:` tags in the HTML the
server sends for each URL. A snapshot taken at build time does not give them
per-URL content: have the server that answers the URL write `og:title`,
`og:description` and `og:image` into the page it sends.

### What happens at boot

`App` replaces the snapshot with the live UI and carries over what the reader
did to it in the meantime: entered text, checked boxes and radios, picked
options, opened disclosures, the focused control with its caret, the text
selection and the scroll positions. A control whose value the reader changed
fires its callback once, after the program's entry point has returned.

The callbacks run in document order, the focused control last, each with what
the reader entered there. Two entries that meet in one value, such as two
fields bound to the same state, end as if they had been typed in that order:
the last one stands, every bound field shows it, and the page logs a console
warning that an entry was replaced. An entry is dropped, with the same warning,
when an earlier callback changed the list an option was picked from or removed
the control, as a `ForEach` that rebuilds its rows does: a new control in the
same place may belong to another record.

Snapshot and live elements are matched by position. Where a list of elements
differs from the live one (another tag, another number of children, another
placeholder, or a control beside different text), nothing beneath it is carried
over, so a value never moves into another field. The elements themselves are
new: a running input-method composition and the browser's undo history for a
field do not survive, and neither does a chosen file.

## Limitations

- **No file system access** beyond the File System Access API (`window.showDirectoryPicker()`)
- **No raw TCP/UDP sockets** — only `fetch()` and `WebSocket`
- **No subprocess spawning** — `child_process.exec` etc. are no-ops
- **No native databases** — SQLite, Postgres, MySQL drivers don't compile to web
- **CORS** applies to all `fetch()` calls — third-party APIs must allow your origin
- **localStorage**, not real keychain — fine for preferences, not for secrets
- Source-mapped stack traces are JS-only; WASM stack frames show `wasm-function[N]`

## Minification (`--target web-legacy`)

Use `--minify` to minify the embedded JS runtime bridge in the HTML output. `--target web` has no such bridge to minify: `--minify` has no effect there and says so. The Rust-native JS minifier strips comments, collapses whitespace, and mangles internal identifiers, compressing the runtime from ~3,400 lines to ~180.

```bash
perry app.ts -o app --target web-legacy --minify
```

## Example: Counter App

```typescript
{{#include ../../examples/platforms/ui/counter_app.ts:counter}}
```

```bash
perry counter.ts -o counter --target web
python3 -m http.server 8765 --directory counter   # then open http://localhost:8765/
```

## Example: Real-World App (Mango MongoDB GUI)

The [Mango](https://github.com/MangoQuery/app) MongoDB GUI — 50 modules, 998 functions, classes, async functions, fetch with custom headers, the Hone code editor — compiles to a single 4 MB HTML file via `--target web-legacy` and renders its full UI (welcome screen, query view, edit view) in the browser. SQLite-backed connection storage gracefully degrades to an in-memory transient store on web; the rest of the app works the same as the native version.

## Next Steps

- [Platform Overview](overview.md) — All platforms
- [UI Overview](../ui/overview.md) — UI system
- [Threading](../threading/overview.md) — Web Worker threading
