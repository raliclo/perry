- **`Hash.update`, `Hmac.update` and `sign`/`verify` `update` read a string in
  its encoding.** `latin1`, `binary`, `ascii` and `utf16le` were hashed as
  UTF-8, and a `base64` string with mixed alphabets or no padding as nothing,
  so the digest was wrong with no error. `createSign` and `createVerify`
  ignored every encoding, `hex` and `base64` included. The stream methods
  `write` and `end` of both follow. An encoding that is an object no longer
  crashes the program (#17589).
- **String keys and tags honour their encoding.** `createHmac` and
  `createCipheriv` read `options.encoding`, `setAAD` its own, and `setAuthTag`
  its second argument. The DiffieHellman methods read and write every string
  encoding and throw `ERR_UNKNOWN_ENCODING` for an unknown one.
- **Strings become bytes by UTF-16 code unit.** `Buffer.from`, `alloc`,
  `fill`, `write`, `indexOf` and `byteLength` with `latin1` or `ascii` keep the
  low byte of each code unit, so an astral character is two bytes. A lone
  surrogate is U+FFFD in `utf8` and itself in `utf16le`. The same holds for
  passwords, salts, keys and IVs. `buf.fill(text, encoding)` no longer ignores
  the encoding.
- An EC JWK with an unknown `crv` throws `ERR_CRYPTO_INVALID_CURVE`,
  `cipher.update` rejects data that is no string or view, and
  `util.format("%s")` prints `1n`, `-0` and boxed primitives as Node does.
