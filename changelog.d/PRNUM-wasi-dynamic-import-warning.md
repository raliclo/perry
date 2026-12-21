`await import("node:wasi")` emits the WASI `ExperimentalWarning` as a `process` `warning` event, as a static `import` already did and as Node does.
