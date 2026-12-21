- **P-384 and P-521 keys work as JWKs.** `generateKeyPairSync("ec")` with
  `namedCurve: "secp384r1"` or `"secp521r1"` and a `jwk` encoding returns a key
  on that curve instead of a P-256 key. `KeyObject.export({ format: "jwk" })`
  of a P-384 / P-521 key, and `createPrivateKey` / `createPublicKey` of a
  P-384 / P-521 JWK, work as in Node (#17156). An unsupported curve name still
  generates P-256 (#17011).
