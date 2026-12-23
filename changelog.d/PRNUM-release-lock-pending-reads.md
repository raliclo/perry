- **`reader.releaseLock()` settles the reads that still wait.** They stayed in
  the stream and took the next chunk from the reader that came after. They now
  reject with a `TypeError`, and so does `reader.closed`. When the source answers
  the `byobRequest` of a released reader, the bytes go to the next reader. A pipe
  that a signal stopped no longer takes a later chunk either (#17896).
