A TLS client (`tls.connect`, `https`, `http2.connect`) takes a PKCS#8 key encrypted with PBKDF2 HMAC-SHA1, and trusts the certificates that its `pfx` holds beside its own, as in Node.
