# WebAssembly / Web

Perry compiles TypeScript apps to **WebAssembly** for the browser using `--target wasm` or its alias `--target web`. Both flags route through the same backend (`perry-codegen-wasm`) and produce the same output: a self-contained HTML file with embedded WASM bytecode and a thin JavaScript bridge for DOM widgets and host APIs.

There used to be a separate JavaScript-emitting `--target web` (`perry-codegen-js`); it was consolidated into the WASM target so browser apps get near-native performance, FFI imports, and Web Worker threading "for free".

## Building

```bash
# Self-contained HTML (default)
perry app.ts -o app --target web
open app.html

# Same thing
perry app.ts -o app --target wasm

# Raw .wasm binary (no HTML wrapper)
perry app.ts -o app.wasm --target wasm
```

The default output is a single `.html` file containing a base64-embedded WASM binary, the `wasm_runtime.js` bridge, and a `bootPerryWasm()` call that instantiates the module. Open it directly in any modern browser — no build step, no server required for simple apps.

> **Note**: Apps that use `fetch()` or other web platform APIs that depend on a real origin must be served over HTTP (file:// URLs run into CORS / "Failed to fetch" errors). Any local static server works:
> ```bash
> python3 -m http.server 8765
> open http://localhost:8765/app.html
> ```

## Split layout

`--web-layout split` writes the same page as five files, for a site that wants
browsers to cache the bulky parts and a Content-Security-Policy without
`'unsafe-inline'`:

```bash
perry app.ts -o dist/app --target web --web-layout split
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

A prerendered snapshot carries `style="…"` attributes, which a `style-src`
without `'unsafe-inline'` refuses; the live UI sets its styles through the
CSSOM, which CSP allows.

The split page needs an `http(s)` origin: Chrome does not `fetch()` from
`file:` URLs. `perry-web-prerender` renders a split page from a loopback server
over the page's directory unless `--url` is given.

In the split runtime, `bootPerryWasmFrom(source, ffiImports)` takes a URL (or
URL string), a `fetch` `Response`, or the module's bytes; `bootPerryWasm` still
takes base64. `window.__perryWasmB64` is defined on demand from the downloaded
bytes, so the [Web Worker](#web-worker-threading) pool starts the same way in
both layouts.

## JavaScript libraries

A program can drive a JavaScript library the page loads, such as three.js, GSAP
or reveal.js, by declaring its global (`declare const gsap: any;`) and naming
the file at compile time:

```bash
perry main.ts -o dist/app --target web --web-layout split \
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

The widget tree and the library meet through the DOM:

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

## How It Works

The `perry-codegen-wasm` crate compiles HIR directly to WASM bytecode using `wasm-encoder`. The output WASM:

- Imports ~280 host functions under the `rt` namespace (string ops, math, console, JSON, classes, closures, promises, fetch, etc.)
- Imports user-declared FFI functions under the `ffi` namespace
- Exports `_start`, `memory`, `__indirect_function_table`, and every user function as `__wasm_func_<idx>` (so async function bodies compiled to JS can call back into WASM)

The NaN-boxing scheme matches the native `perry-runtime` — f64 values with STRING_TAG/POINTER_TAG/INT32_TAG — so the same value representation is used across native and WASM targets. The JS bridge wraps every host import with bit-level reinterpretation so f64 NaN-boxed values pass through the BigInt-based JS↔WASM i64 boundary intact (BigInt(NaN) would otherwise throw).

## Supported Features

- **Full TypeScript language**: classes (with constructors, methods, getters/setters, inheritance, fields), async/await, closures (with captures), generators, destructuring, template literals, generics, enums, try/catch/finally
- **Module system**: cross-module imports, top-level `const`/`let` (promoted to WASM globals), circular imports
- **Standard library**: String/Array/Object methods, Map/Set, JSON, Date, RegExp, Math, Error, URL/URLSearchParams, Buffer, Promise (with `.then`/`.catch`/`.allSettled`/`.race`/`.any`/`.all`)
- **Async**: `async`/`await` (compiled to JS Promises), `setTimeout`/`setInterval`, `fetch()` with full request options (method, headers, body)
- **Threading**: `perry/thread` `parallelMap`/`parallelFilter`/`spawn` via Web Worker pool with one WASM instance per worker (see [Threading](../threading/overview.md))
- **DOM-based UI**: every widget in `perry/ui` (`VStack`, `HStack`, `ZStack`, `Text`, `Button`, `TextField`, `Toggle`, `Slider`, `ScrollView`, `Picker`, `Image`, `Canvas`, `Form`, `Section`, `NavigationStack`, `Table`, `LazyVStack`, `TextArea`, etc.) maps to a DOM element with flexbox layout. State bindings (`bindText`/`bindSlider`/`bindToggle`/`bindForEach`/...) work via reactive subscribers.
- **System APIs**: `localStorage`-backed preferences/keychain, dark mode detection (`prefers-color-scheme`), Web Notifications, clipboard, file open/save dialogs, File System Access API, Web Audio capture
- **FFI**: `declare function` declarations become WASM imports under the `ffi` namespace
- **Compile-time i18n**: `perry/i18n` `t()` calls work the same as native targets

Array `splice(start, deleteCount, ...items)` evaluates its arguments left to right
before changing the array, inserts every supplied item, and returns the removed
elements. With no insertion items, it only deletes; omitting `deleteCount`
deletes from `start` to the end.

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

**Auto-stub for missing imports.** The `ffi` namespace is wrapped in a `Proxy` so any FFI function the host doesn't provide is auto-stubbed with a no-op that returns `TAG_UNDEFINED`. This means apps that use native libraries (e.g. Hone Editor's 56 `hone_editor_*` functions) can still instantiate and run in the browser even without the native bindings — the relevant features are simply no-ops.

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
- **Core ops**: console, math, JSON, JSON.parse/stringify, Date, RegExp, URL, Map, Set, Buffer, fetch
- **Closure dispatch**: indirect function table + capture array, with `closure_call_0/1/2/3/spread`
- **Class dispatch**: `class_new`, `class_call_method`, `class_get_field`, `class_set_field`, parent table for inheritance
- **DOM widgets**: 168+ `perry_ui_*` functions covering every widget in `perry/ui`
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

## Minification

Use `--minify` to minify the embedded JS runtime bridge in the HTML output. The Rust-native JS minifier strips comments, collapses whitespace, and mangles internal identifiers, compressing the runtime from ~3,400 lines to ~180.

```bash
perry app.ts -o app --target web --minify
```

## Example: Counter App

```typescript
{{#include ../../examples/platforms/ui/counter_app.ts:counter}}
```

```bash
perry counter.ts -o counter --target web
open counter.html
```

## Example: Real-World App (Mango MongoDB GUI)

The [Mango](https://github.com/MangoQuery/app) MongoDB GUI — 50 modules, 998 functions, classes, async functions, fetch with custom headers, the Hone code editor — compiles to a single 4 MB HTML file via `--target web` and renders its full UI (welcome screen, query view, edit view) in the browser. SQLite-backed connection storage gracefully degrades to an in-memory transient store on web; the rest of the app works the same as the native version.

## Next Steps

- [Platform Overview](overview.md) — All platforms
- [UI Overview](../ui/overview.md) — UI system
- [Threading](../threading/overview.md) — Web Worker threading
