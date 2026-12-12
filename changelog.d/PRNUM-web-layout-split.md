- **`--web-layout split` for `--target web`.** Writes
  `perry-runtime.<hash>.css` and `perry-runtime.<hash>.js` (the page rules and
  the bridge, identical across apps built by the same compiler and `--minify`
  setting), `<stem>.<hash>.js` (the app's async code and boot call),
  `<stem>.<hash>.wasm` and `<stem>.html` with no inline script or style, so a
  site can serve the hashed files as immutable and run the page under
  `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'`. The module loads
  with `WebAssembly.instantiateStreaming`, falling back to a plain download
  when the server sends another Content-Type. The single-file page stays the
  default and is unchanged.
- **`--web-css`, `--web-script` and `--web-module [NAME=]URL` for
  `--target web`.** The page links the stylesheets and loads the classic
  scripts before Perry's own, and the boot `import()`s each module in order
  before the program starts (`NAME=` stores the namespace on `globalThis`), so
  a program can drive a library the page loads, such as three.js, GSAP or
  reveal.js, in either layout without editing the generated HTML. A `.wasm`
  output refuses the flags.
