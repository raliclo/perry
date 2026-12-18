`node:wasi` exports `WASI` and `default` only: `wasiImport` is a property of a `WASI` instance, not a module export, so `Object.keys(await import("node:wasi"))` matches Node.
