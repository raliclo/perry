// secp256k1 keys and signatures written by OpenSSL. It signs with a high `s`
// as often as with a low one, and both verify, as DER and as r || s.
import * as crypto from "node:crypto";

const data = Buffer.from("secp256k1 message");
const jwk = {
  kty: "EC",
  x: "LIwx_J-ZDGtV44ZaGEpM5Q4JSB8urrPmDsHOoTpq5kU",
  y: "ZLleT9tpSMA4bhibAGop9oZ2mwEXBCdeRFmCLcMygIU",
  crv: "secp256k1",
  d: "ya-p2EW6dRZrXCFXZ7HWk05Qw9s26JsSe4piKxIPZyE",
};
const pkcs8 = `-----BEGIN PRIVATE KEY-----
MIGEAgEAMBAGByqGSM49AgEGBSuBBAAKBG0wawIBAQQgya+p2EW6dRZrXCFXZ7HW
k05Qw9s26JsSe4piKxIPZyGhRANCAAQsjDH8n5kMa1XjhloYSkzlDglIHy6us+YO
wc6hOmrmRWS5Xk/baUjAOG4YmwBqKfaGdpsBFwQnXkRZgi3DMoCF
-----END PRIVATE KEY-----
`;
const sec1 = `-----BEGIN EC PRIVATE KEY-----
MHQCAQEEIMmvqdhFunUWa1whV2ex1pNOUMPbNuibEnuKYisSD2choAcGBSuBBAAK
oUQDQgAELIwx/J+ZDGtV44ZaGEpM5Q4JSB8urrPmDsHOoTpq5kVkuV5P22lIwDhu
GJsAain2hnabARcEJ15EWYItwzKAhQ==
-----END EC PRIVATE KEY-----
`;
const spki = `-----BEGIN PUBLIC KEY-----
MFYwEAYHKoZIzj0CAQYFK4EEAAoDQgAELIwx/J+ZDGtV44ZaGEpM5Q4JSB8urrPm
DsHOoTpq5kVkuV5P22lIwDhuGJsAain2hnabARcEJ15EWYItwzKAhQ==
-----END PUBLIC KEY-----
`;
// r || s, by digest: a low `s`, then a high one.
const signatures: Record<string, string[]> = {
  sha256: [
    "e04be714427bbbf7be3b5d4e5780bb4913183ccddc88b52df90bb6dfd875e7301e432bc68f577d40653f2deea408b3dbf2f68d65c4423e0431b2a22b593b739b",
    "273ff5c8aec73f1eb9e1076848fb508efecaa186393e899a257a48be5122e254fb72fd75df6902a6e635db761215f9dc398c7d4880a8d4c0a6597e95cc17afb8",
  ],
  sha1: [
    "e7e41ce2205967429d4f4c00b36c178b49b46dcbab1d115cd23a0c110cec7c815c9a20e5c71320de728589993b41e4d73882e56f80d74704f41bf36171feb796",
    "93242be92edc8bf634cd3db19c009ef5672e165d23c6f7a49154819da5997c28bc6ed5907703b03dc69e871902f73dd418f7c93c740f73cd10c1b362287d1425",
  ],
};
const derInteger = (bytes: Buffer) => {
  const value = bytes[0] & 0x80 ? Buffer.concat([Buffer.from([0]), bytes]) : bytes;
  return Buffer.concat([Buffer.from([2, value.length]), value]);
};
const toDer = (raw: Buffer) => {
  const body = Buffer.concat([derInteger(raw.subarray(0, 32)), derInteger(raw.subarray(32))]);
  return Buffer.concat([Buffer.from([0x30, body.length]), body]);
};

const privateKeys: [string, crypto.KeyObject][] = [
  ["jwk", crypto.createPrivateKey({ key: jwk, format: "jwk" })],
  ["pkcs8", crypto.createPrivateKey(pkcs8)],
  ["sec1", crypto.createPrivateKey(sec1)],
];
const { d: _d, ...publicJwk } = jwk;
const publicKeys: [string, crypto.KeyObject][] = [
  ["jwk", crypto.createPublicKey({ key: publicJwk, format: "jwk" })],
  ["spki", crypto.createPublicKey(spki)],
  ["private", crypto.createPublicKey(pkcs8)],
];
for (const [name, key] of [...privateKeys, ...publicKeys]) {
  console.log(name, key.type, key.asymmetricKeyType, key.asymmetricKeyDetails, key.export({ format: "jwk" }));
}
console.log("pkcs8 export:", privateKeys[0][1].export({ type: "pkcs8", format: "pem" }) === pkcs8);
console.log("spki export:", publicKeys[0][1].export({ type: "spki", format: "pem" }) === spki);

for (const [digest, [low, high]] of Object.entries(signatures)) {
  for (const [half, hex] of [["low", low], ["high", high]]) {
    const raw = Buffer.from(hex, "hex");
    const other = Buffer.from("another message");
    for (const [name, key] of publicKeys) {
      const p1363 = { key, dsaEncoding: "ieee-p1363" as const };
      console.log(digest, half, name,
        crypto.verify(digest, data, p1363, raw),
        crypto.verify(digest, data, key, toDer(raw)),
        crypto.createVerify(digest).update(data).verify(key, toDer(raw)),
        crypto.createVerify(digest).update(data).verify(p1363, raw),
        crypto.verify(digest, other, p1363, raw),
        crypto.verify(digest, other, key, toDer(raw)),
        crypto.verify(digest, data, key, raw));
    }
  }
}

for (const digest of ["sha1", "sha224", "sha256", "sha384", "sha512"]) {
  for (const [name, key] of privateKeys) {
    const p1363 = { key, dsaEncoding: "ieee-p1363" as const };
    const raw = crypto.sign(digest, data, p1363);
    console.log(digest, name, raw.length,
      crypto.verify(digest, data, { key: spki, dsaEncoding: "ieee-p1363" }, raw),
      crypto.verify(digest, data, spki, crypto.sign(digest, data, key)),
      crypto.createVerify(digest).update(data).verify(spki, crypto.createSign(digest).update(data).sign(key)));
  }
}

const alice = crypto.createECDH("secp256k1");
alice.setPrivateKey(Buffer.from(jwk.d, "base64url"));
const bob = crypto.createECDH("secp256k1");
bob.setPrivateKey("02", "hex");
console.log("ecdh:", alice.getPublicKey("hex", "compressed"), alice.computeSecret(bob.getPublicKey()).toString("hex"));
console.log("listed:", crypto.getCurves().includes("secp256k1"));
