- **`new Response(Bun.file(path))` sends the file.** A `Bun.file(...)` used as
  a `Response` body was coerced with ToString, so `Bun.serve` static-file
  handlers answered `[object Object]`. The body is now the file's bytes, with
  the `Content-Type` Bun gives its extension.
