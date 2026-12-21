- **Strings in `Promise.all` and `console.log`.** `Promise.all("abc")`,
  `allSettled`, `any`, `race` and `new AggregateError("ab")` treated a short
  inline string (five bytes or fewer) as empty instead of iterating its code
  points. `console.log` printed an empty line (a top-level string, `%s`, a
  template) or `[invalid utf8]` (a string inside an array or object) for a
  string holding a lone surrogate. A lone surrogate now prints as U+FFFD, as
  node's UTF-8 stream writes it, and an inspected string escapes it as
  `\ud800` the way `util.inspect` does (#17149).
