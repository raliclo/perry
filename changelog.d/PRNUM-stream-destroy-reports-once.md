### Fixed

- `stream.finished()` with a `signal` calls back once, for the stream or for the abort, whichever comes first.
- `stream.errored` keeps the error `destroy()` was given when `_destroy` reports another one. An async iterator of a stream with `emitClose: false` fails with it also when `_destroy` finishes later; it could wait forever.
- A write that fails after `destroy()` runs the callbacks of the writes behind it and of `end()`.
- A write after `end()` on an unread Duplex that the program destroyed reaches only its callback, and a stream emits its error once.
