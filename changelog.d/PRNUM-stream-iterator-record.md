`for await` over a Readable keeps the iterator's state in a stream record instead of hidden properties, and a stream made by its own constructor is not searched again for its listener map.
