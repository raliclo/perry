`for await` over a Readable and `write()` on a Writable no longer look the same state up several times for every chunk, which made such loops up to 9 % slower.
