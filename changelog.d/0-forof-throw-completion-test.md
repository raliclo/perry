- **Regression test for a throw out of a for-of body (#12594).** A value
  thrown out of a for-of loop reached the enclosing `catch` as `undefined`
  until #12738, which broke Hono's SmartRouter fallback to TrieRouter. A
  parity case now pins the thrown value for arrays, nested loops, Set, Map,
  generators, a custom iterator with `return()`, and Hono's
  catch-convert-rethrow shape.
