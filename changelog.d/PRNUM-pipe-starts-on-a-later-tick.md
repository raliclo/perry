node:stream: `pipe()` and `pipeline()` start a source that already holds data on the next tick, as in Node, so a listener added to the destination right after the call hears every chunk.
