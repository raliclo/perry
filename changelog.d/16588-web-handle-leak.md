- **Web: unreachable objects and strings are collected.** On `--target web` / `--target wasm`
  every object, array and closure a program allocated stayed in the runtime's
  handle store, and every string that crossed into WASM in its string table, for
  the life of the page, so a long-lived page grew without bound
  (about 155 handles and 20 KB per interaction in a React 19 widget). Both are
  now swept at a macrotask once either outgrows a threshold: an entry survives while a
  WASM global, a live closure's captures, the pending exception or foreign code can
  still name it. A churn of 1M objects ends with 5 live handles instead of 2.4M, and
  the page heap at 1.3 MB instead of 255 MB. Collection waits while an async body is
  suspended.
  A dropped string's id is reused rather than deleted from the table, because a sparse
  table becomes a V8 dictionary that made every string operation slower and doubled
  the DOM time per update.
