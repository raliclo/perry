# GSAP tweens on perry/ui widgets

GSAP 3.15.1 animates perry/ui widgets that it finds by CSS selector: a box by
the id `widgetSetId` gave it, and three dots by the class `widgetSetClass` gave
them. The tweens' `onUpdate`/`onComplete` callbacks are Perry closures.

## Build

From this directory:

```bash
../fetch-libs.sh   # npm pack gsap@3.15.1, check its SHA-1, copy dist/gsap.min.js to vendor/
perry main.ts --target web --web-layout split -o dist/gsap --web-script ../vendor/gsap.min.js
```

GSAP is a classic (UMD) script, so `--web-script` puts a `<script src>` before
Perry's scripts and `gsap` exists when the program starts
(`declare const gsap: any`).

| File | Bytes |
|------|------:|
| `gsap.html` | 425 |
| `gsap.<hash>.js` | 216 |
| `gsap.<hash>.wasm` | 15,085 |
| `perry-runtime.<hash>.js` | 404,758 |
| `perry-runtime.<hash>.css` | 242 |
| `vendor/gsap.min.js` | 73,357 |

## Serve

```bash
node ../serve.mjs . 8000
# http://127.0.0.1:8000/dist/gsap.html   the Perry app
# http://127.0.0.1:8000/plain.html       the same tweens in plain JS
```

Any static server works; `application/wasm` for `.wasm` lets the browser compile
the module while it downloads. CSP actually needed: the strict default.

```
Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'
```

GSAP writes `element.style` through the CSSOM, which `style-src 'self'` allows.

## Parity note

`plain.html` + `plain.js` + `plain.css` hold the same elements as static
markup and run the same two tweens. In headless Chrome both end with

```
GSAP dots complete 1
GSAP box complete updates>0 true transform translate(200px, 0px) rotate(90deg) opacity 0.5
```

and the box's computed transform is `matrix(0, 1, -1, 0, 200, 0)`, opacity
`0.5`, the dots back at opacity 1, and the status text `done`.

What matches: the selectors, the final styles, the callbacks and their order.

What differs:

- The selectors resolve only once the widgets are in the document, so the
  program starts the tweens after `App(...)`, which mounts the body in
  `#perry-root`. The plain page's markup exists before its deferred script runs.
- The widgets are `<div>`s Perry styles inline (size, background) inside
  flexbox stacks; the plain page styles its own `<div>`s from `plain.css`.
  Perry's CSS reset applies to the whole page.
- Start-up waits for the `.wasm` to load and instantiate.
