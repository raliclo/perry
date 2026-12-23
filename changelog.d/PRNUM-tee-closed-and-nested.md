- **`ReadableStream.prototype.tee()`: a branch can be tee'd again, and its
  reader's `closed` promise settles.** A tee of a tee, and so a clone of a
  cloned `Response`, hung; `closed` stayed pending after the last chunk.
