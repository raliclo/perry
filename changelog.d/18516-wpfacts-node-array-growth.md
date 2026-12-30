On macOS the whole-program analysis needs up to a quarter less memory at its
peak: when the array of its nodes doubles, each part of the old one is given
back as soon as it is copied. A four-line program that imports zod compiled in
2.0 GB, a quarter of which was the second copy of that array.
