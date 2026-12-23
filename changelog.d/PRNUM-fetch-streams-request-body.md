- `fetch()` sends a stream body while it is read, chunked or with the
  program's `Content-Length`. A server that reads slowly holds the stream
  back, and one that answers early ends it.
