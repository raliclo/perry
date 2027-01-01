### Performance

- `TextEncoder.prototype.encodeInto` makes its result object with both keys in place instead of adding `read` and `written` one after the other. React's server renderer calls it once for every short piece of text.
