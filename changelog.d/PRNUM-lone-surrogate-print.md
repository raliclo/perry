- **`console.log` of a string with a lone surrogate.** The printed text was
  empty (a top-level string, `%s`, a template) or `[invalid utf8]` (a string
  inside an array or object). A lone surrogate now prints as U+FFFD, as
  node's UTF-8 stream writes it, and an inspected string escapes it as
  `\ud800` the way `util.inspect` does (#17149).
