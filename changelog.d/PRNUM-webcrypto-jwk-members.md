- **A JWK from `subtle.exportKey` names its usages and algorithm.** `key_ops`,
  `ext` and `alg` were missing from the JWKs of most key types: `alg` from
  Ed25519, Ed448, AES and HMAC keys, `key_ops` and `ext` from all but ML-KEM and
  ML-DSA keys. The members come in Node's order (#17156).
