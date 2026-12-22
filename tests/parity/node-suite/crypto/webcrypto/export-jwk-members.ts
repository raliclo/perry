// subtle.exportKey("jwk") names the key's usages (`key_ops`), extractability
// (`ext`) and algorithm (`alg`) before the key's own members, and the result
// imports again.
const { subtle } = crypto;
const secretMembers = ["k", "n", "e", "d", "p", "q", "dp", "dq", "qi", "x", "y"];
const shape = (jwk: any) =>
  JSON.stringify(jwk, (name, value) => (secretMembers.includes(name) ? typeof value : value));

const secrets: [any, any[]][] = [
  [{ name: "AES-GCM", length: 128 }, ["unwrapKey", "wrapKey", "decrypt", "encrypt"]],
  [{ name: "AES-CBC", length: 192 }, ["decrypt"]],
  [{ name: "AES-CTR", length: 256 }, ["encrypt"]],
  [{ name: "AES-KW", length: 256 }, ["unwrapKey", "wrapKey"]],
  [{ name: "HMAC", hash: "SHA-1" }, ["verify", "sign"]],
  [{ name: "HMAC", hash: "SHA-256" }, ["sign"]],
  [{ name: "HMAC", hash: { name: "SHA-384" } }, ["sign"]],
  [{ name: "HMAC", hash: "SHA-512" }, ["verify"]],
];
for (const [algorithm, usages] of secrets) {
  const key = (await subtle.generateKey(algorithm, true, usages)) as CryptoKey;
  const jwk = await subtle.exportKey("jwk", key);
  const again = await subtle.importKey("jwk", jwk, algorithm, false, usages);
  console.log(shape(jwk), again.usages.join(), again.extractable);
}

const pairs: [any, any[]][] = [
  ["Ed25519", ["sign", "verify"]],
  ["X25519", ["deriveBits", "deriveKey"]],
  [{ name: "ECDSA", namedCurve: "P-256" }, ["sign", "verify"]],
  [{ name: "ECDH", namedCurve: "P-384" }, ["deriveBits"]],
];
const rsa = { modulusLength: 1024, publicExponent: new Uint8Array([1, 0, 1]), hash: "SHA-256" };
pairs.push([{ ...rsa, name: "RSASSA-PKCS1-v1_5" }, ["sign", "verify"]]);
pairs.push([{ ...rsa, name: "RSA-PSS" }, ["verify", "sign"]]);
pairs.push([{ ...rsa, name: "RSA-OAEP" }, ["wrapKey", "encrypt", "unwrapKey", "decrypt"]]);
for (const [algorithm, usages] of pairs) {
  const pair = (await subtle.generateKey(algorithm, true, usages)) as CryptoKeyPair;
  for (const key of [pair.publicKey, pair.privateKey]) {
    const jwk = await subtle.exportKey("jwk", key);
    const again = await subtle.importKey("jwk", jwk, algorithm, true, key.usages);
    const same = shape(await subtle.exportKey("jwk", again)) === shape(jwk);
    console.log(shape(jwk), again.type, again.usages.join(), same);
  }
}
