An ML-KEM or ML-DSA private key whose seed and expanded key do not match is refused with `ERR_OSSL_INVALID_KEY` by `createPrivateKey`, and bytes after such a key are ignored, as in Node.
