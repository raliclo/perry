`pipeline()` with function stages writes every chunk to a destination that calls back later. A source that was complete at the call, such as `Readable.from(array)`, lost all chunks but the first.
