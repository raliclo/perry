- **WebAssembly exports take and return `externref`.** An exported function
  whose signature has an `externref` parameter or result no longer throws
  `Unsupported export signature`: the argument crosses as the JavaScript
  value itself (null as the null reference) and comes back as the same value,
  the same identity for an object (#17167). An `externref` payload is now an
  index into a rooted runtime table rather than the value's bits, so the value
  stays alive and correct across a collection that moves it, for import
  arguments and results and `externref` table elements too.
