- **`--web-layout split` for `--target web`.** Writes
  `perry-runtime.<hash>.css` and `perry-runtime.<hash>.js` (the page rules and
  the bridge, identical across apps built by the same compiler and `--minify`
  setting), `<stem>.<hash>.js` (the app's async code and boot call),
  `<stem>.<hash>.wasm` and `<stem>.html` with no inline script or style, so a
  site can serve the hashed files as immutable and run the page under
  `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'`. The module loads
  with `WebAssembly.instantiateStreaming`, falling back to a plain download
  when the server sends another Content-Type. The single-file page stays the
  default and is unchanged. `perry-web-prerender` renders a split page from a
  loopback server over its directory.
