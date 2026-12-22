- **Asymmetric keys are written and read in the encoding asked for.** `type`
  picks PKCS#1, PKCS#8, SEC1 or SPKI for `KeyObject.export` and
  `generateKeyPair`, where PEM output ignored it; a missing or unfit `type`
  throws as in Node. `generateKeyPair` returns a Buffer for `format: "der"`,
  encrypted when asked, and a JWK of an Ed25519 or X25519 key for `"jwk"`;
  both were KeyObjects. `createPrivateKey`, `createPublicKey`, `sign` and
  `verify` read `{ key, format: "der", type, encoding, passphrase }` (#17156).
- **Signing refuses what it cannot do.** `crypto.sign` and `crypto.verify` with
  an RSA or EC key and an unknown digest throw `ERR_CRYPTO_INVALID_DIGEST`
  instead of returning an empty signature, and use SHA-256 for a `null` digest.
  `createSign` and `createVerify` throw it for the name, and
  `ERR_CRYPTO_UNSUPPORTED_OPERATION` for an Ed25519 key.
