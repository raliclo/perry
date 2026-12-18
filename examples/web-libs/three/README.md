# three.js on a perry/ui Canvas

A cube spins in three.js 0.187.0. Perry owns the page and the widget tree;
three.js renders into the `<canvas>` of a perry/ui `Canvas`, which the program
gets with `widgetElement(view)`.

## Build

From this directory:

```bash
../fetch-libs.sh   # npm pack three@0.187.0, check its SHA-1, copy build/three.{module,core}.js to vendor/
perry main.ts --target web --web-layout split -o dist/three \
  --web-module THREE=../vendor/three.module.js
```

three.js 0.187 ships only ES modules, so it loads with `--web-module`: the boot
`import()`s it, stores the namespace as `globalThis.THREE`, and only then starts
the program, which reads it through `declare const THREE: any`. `dist/` holds
the page, the shared runtime (`perry-runtime.<hash>.{css,js}`), the app script
and the `.wasm`:

| File | Bytes |
|------|------:|
| `three.html` | 378 |
| `three.<hash>.js` | 455 |
| `three.<hash>.wasm` | 12,308 |
| `perry-runtime.<hash>.js` | 404,758 |
| `perry-runtime.<hash>.css` | 242 |
| `vendor/three.module.js` + `three.core.js` | 658,900 + 1,474,799 |

## Serve

The page needs an `http(s)` origin (Chrome does not `fetch()` the module from
`file:`). Any static server works; one that sends `.wasm` as `application/wasm`
lets the browser compile it while it downloads. `../serve.mjs` does, and sends
the CSP the page is meant to run under:

```bash
node ../serve.mjs . 8000
# http://127.0.0.1:8000/dist/three.html   the Perry app
# http://127.0.0.1:8000/plain.html        the same scene in plain JS
```

CSP actually needed: the strict default and nothing more.

```
Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'
```

`'wasm-unsafe-eval'` is for Perry's module; three.js needs no addition.

## Parity note

`plain.html` + `plain.js` is the same scene written as a plain ES module that
imports `vendor/three.module.js` and draws into a static `<canvas>`. Both log,
at frame 60, the pixel at the canvas centre (the cube) and at a corner (the
background), read right after `render`. In headless Chrome both print

```
THREE frames 60 calls 1 triangles 12 center 81,60,226,255 corner 32,32,40,255
```

What matches: the renderer, scene graph, draw calls, triangle count and the
pixels; the animation loop runs at the display rate in both.

What differs:

- The canvas sits in Perry's `#perry-root`, a flexbox column, under the status
  text. Without `widgetSetWidth`/`widgetSetHeight` the stack stretches the
  element to the window while the drawing buffer stays 320x240, so the program
  pins its size; the plain page needs no such step.
- Perry adds its CSS reset (`margin: 0; padding: 0; box-sizing: border-box`;
  `html, body` fill the viewport with `overflow: hidden`).
- Start-up is asynchronous in both, but longer for Perry: the module import,
  then the `.wasm` fetch and instantiation, then the program. The plain page
  starts as soon as the module graph has loaded.
- three.js is reached through a global (`declare const THREE: any`), not
  `import * as THREE from "three"`: Perry compiles an npm import itself rather
  than leaving it to the browser.
- The status line updates through `textSetString` instead of `textContent`.

`Canvas` takes its 2D context on the first draw, so a `Canvas` the program never
draws on through perry/ui is free to become a WebGL canvas.
