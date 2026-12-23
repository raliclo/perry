- **`Readable.toWeb()`, `Writable.toWeb()` and `Duplex.toWeb()` return real web
  streams in every program.** In a program that used no other web stream API
  the result was a plain object with little more than `getReader()` or
  `getWriter()`: no `pipeTo()`, `tee()`, `locked` or async iteration.
