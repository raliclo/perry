
// === Split layout boot (appended to the runtime only by --web-layout split) ===

// The module's bytes, kept for perry/thread workers: they compile their own copy from bytes.
let __perryWasmBytes = null;

function __perryBytesToBase64(bytes) {
  const u8 = ArrayBuffer.isView(bytes)
    ? new Uint8Array(bytes.buffer, bytes.byteOffset, bytes.byteLength)
    : new Uint8Array(bytes);
  let s = '';
  for (let i = 0; i < u8.length; i += 0x8000) {
    s += String.fromCharCode.apply(null, u8.subarray(i, i + 0x8000));
  }
  return btoa(s);
}

// Takes the place of `document.head.appendChild(s)` for the runtime's CSS reset: a
// constructed sheet applies under a CSP whose style-src refuses inline <style>.
function __perryAdoptStyle(s) {
  if (typeof CSSStyleSheet === 'function' && 'adoptedStyleSheets' in document) {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(s.textContent);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
  } else {
    document.head.appendChild(s);
  }
}

async function __perryInstantiateFrom(source, imports) {
  if (source instanceof ArrayBuffer || ArrayBuffer.isView(source)) {
    __perryWasmBytes = source;
    return WebAssembly.instantiate(source, imports);
  }
  const response = await (source instanceof Response ? source : fetch(source));
  if (!response.ok) {
    throw new Error('loading ' + (response.url || source) + ' failed: HTTP ' + response.status);
  }
  const type = (response.headers.get('Content-Type') || '').split(';')[0].trim().toLowerCase();
  if (type === 'application/wasm' && typeof WebAssembly.instantiateStreaming === 'function') {
    const spare = response.clone();
    const result = await WebAssembly.instantiateStreaming(response, imports);
    __perryWasmBytes = await spare.arrayBuffer();
    return result;
  }
  // instantiateStreaming rejects any other Content-Type.
  __perryWasmBytes = await response.arrayBuffer();
  return WebAssembly.instantiate(__perryWasmBytes, imports);
}

// Boot from a URL (or URL string), a fetch Response, or the module's bytes.
// bootPerryWasm keeps taking base64. The thread pool reads the module from
// window.__perryWasmB64, so that name is served from the kept bytes on demand.
async function bootPerryWasmFrom(source, ffiImports) {
  if (ffiImports) {
    if (typeof __ffiImports === 'undefined') {
      globalThis.__ffiImports = ffiImports;
    } else {
      Object.assign(__ffiImports, ffiImports);
    }
  }
  const imports = wrapImportsForI64(buildImports());
  const { instance } = await __perryInstantiateFrom(source, imports);
  if (typeof window !== 'undefined' && window.__perryWasmB64 === undefined) {
    Object.defineProperty(window, '__perryWasmB64', {
      configurable: true,
      get() { return __perryWasmBytes && __perryBytesToBase64(__perryWasmBytes); },
    });
  }
  wasmInstance = instance;
  wasmMemory = instance.exports.memory;
  __staticStrCount = 0;
  __memFnById = null;
  __i32FnById = null;
  __refreshMem();
  __syncExcFlag();
  __withZeroWasmDepth(() => {
    const savedSp = __getArgSp();
    try {
      // Call the entry point
      if (instance.exports._start) {
        instance.exports._start();
        __buildMemDispatchCache();
      } else if (instance.exports.main) {
        instance.exports.main();
        __buildMemDispatchCache();
      }
    } catch (error) {
      __setArgSp(savedSp);
      throw error;
    }
  });
}
