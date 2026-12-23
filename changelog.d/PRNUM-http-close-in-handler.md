- **`server.close()` in a `node:http` handler, right after a large `res.end()`,
  no longer cuts off the answer.** The connection was destroyed with the bytes
  that still waited for the client; it now closes after the last one, as in Node.
