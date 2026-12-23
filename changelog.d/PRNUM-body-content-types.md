- **A `fetch`, `Request` or `Response` body brings its `Content-Type`.** A
  `URLSearchParams` body was sent without
  `application/x-www-form-urlencoded`, so many servers ignored the form; a
  `Blob` lost its type, and `new Response(formData)` was empty.
- **A blob from `fs.openAsBlob()` works as a body, a `Blob` part, a form entry
  and for `URL.createObjectURL()`.** The text `[object Blob]` was sent instead of
  the file.
