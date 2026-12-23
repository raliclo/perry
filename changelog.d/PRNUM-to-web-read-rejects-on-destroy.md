- **Destroying a `Readable.from()` stream rejects a read of its `Readable.toWeb()`
  stream that waits.** The read stayed open for ever. A promise written to an
  object-mode stream now arrives in the web stream as the same promise.
