# A reveal.js deck mounted with HostView

reveal.js 6.0.2 runs a three-slide deck whose markup the program builds with
the DOM API and mounts in the widget tree with `HostView`:
`<div class="reveal"><div class="slides"><section>…</section>…</div></div>`.
A `slidechanged` listener, a Perry closure, updates a perry/ui `Text`.

## Build

From this directory:

```bash
../fetch-libs.sh   # npm pack reveal.js@6.0.2, check its SHA-1, copy dist/reveal.{js,css} to vendor/
perry main.ts --target web --web-layout split -o dist/reveal \
  --web-css ../vendor/reveal.css --web-script ../vendor/reveal.js
```

`reveal.js` is a classic (UMD) script defining `Reveal`; its stylesheet goes in
with `--web-css`.

| File | Bytes |
|------|------:|
| `reveal.html` | 479 |
| `reveal.<hash>.js` | 218 |
| `reveal.<hash>.wasm` | 16,024 |
| `perry-runtime.<hash>.js` | 404,758 |
| `perry-runtime.<hash>.css` | 242 |
| `vendor/reveal.js` + `reveal.css` | 118,912 + 53,963 |

## Serve

```bash
node ../serve.mjs . 8000
# http://127.0.0.1:8000/dist/reveal.html   the Perry app
# http://127.0.0.1:8000/plain.html         the same deck in plain HTML + JS
```

Any static server works; `application/wasm` for `.wasm` lets the browser compile
the module while it downloads. CSP actually needed: the strict default.

```
Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'
```

reveal.js 6.0.2 inserts no `<style>` element: it sets styles through the CSSOM,
which `style-src 'self'` allows. Headless Chrome reports no CSP violation, also
with `controls` and `progress` switched on. The example leaves out the themes
under `dist/theme/`: `white.css` embeds its fonts as `data:` URLs, which need
`font-src 'self' data:`, and most other themes `@import` Google Fonts, which
needs that origin in `style-src` and `font-src`.

## Parity note

`plain.html` + `plain.js` + `plain.css` are the same deck as static markup.
In headless Chrome both log

```
REVEAL ready total 3 index 0
REVEAL slidechanged 1 seen 1
REVEAL slidechanged 2 seen 1,2
REVEAL after next x2 index 2 isLast true
```

and end with the third section `present`, the status `slide 3 of 3`, a
640x360 `.reveal` carrying the same classes
(`reveal reveal-viewport slide embedded center has-horizontal-slides ready`).

What matches: slide count, navigation, events and their order, reveal's state
classes and the deck's size.

What differs:

- The markup is built at run time and mounted through `HostView`; the plain
  page writes it in HTML. `Reveal.initialize` therefore runs after `App(...)`
  has put the deck in the document.
- The deck is `embedded` and sized with `widgetSetWidth`/`widgetSetHeight`
  inside Perry's flexbox column; the plain page sizes it from `plain.css`.
  `embedded: true` makes reveal size the deck from its element rather than the
  window, which is what a widget in a stack needs; the plain page passes the
  same option so the two stay comparable.
- Perry's CSS reset applies under reveal's stylesheet; reveal's selectors are
  more specific, so the slides look the same.
- Start-up waits for the `.wasm` to load and instantiate.
