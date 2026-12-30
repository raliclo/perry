On macOS the whole-program analysis needs up to a quarter less memory at its
peak: the array of its nodes moves its pages when it doubles, instead of
copying them while the old array is still held.
