- **`node:crypto` supports `secp256k1`.** `generateKeyPair`, `createECDH`,
  `ECDH.convertKey`, `createSign`/`createVerify`, `crypto.sign`/`verify` and the
  PEM (PKCS#8, SEC1, SPKI) and JWK forms of a key work on the curve
  `getCurves()` has always listed, through the RustCrypto `k256` crate. A
  signature with a high `s`, half of what OpenSSL writes, verifies (#17561).
- **`generateKeyPair` checks its encoding options.** An unknown
  `publicKeyEncoding` or `privateKeyEncoding`, `format`, `type` or
  `paramEncoding`, and a `type` that is not one of the key's, throw Node's
  `ERR_INVALID_ARG_VALUE` or `ERR_CRYPTO_INCOMPATIBLE_KEY_OPTIONS` instead of
  being ignored.
- **DiffieHellman no longer falls back to another prime or generator.**
  `createDiffieHellman` generates a modulus of the size asked for, where it
  used one 1024-bit prime for every size; `getDiffieHellman` returns the named
  RFC 2409 / RFC 3526 group, where it ignored the name; and a bad prime, size,
  generator or group name throws Node's error. The generator's encoding, the
  fourth argument, is read.
