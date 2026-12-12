// The cipher and ECDH factories called through a value rather than a static
// `crypto.<name>(...)` site: a named import used as a value, a computed
// namespace read, and a namespace the module also reads as an object (which
// makes every `crypto.createCipheriv(...)` in the module a value call).
import * as crypto from "node:crypto";
import { createCipheriv, createDecipheriv, createECDH } from "node:crypto";

const key = Buffer.from("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f", "hex");
const iv = Buffer.from("a0a1a2a3a4a5a6a7a8a9aaab", "hex");

const c = crypto.createCipheriv("aes-256-gcm", key, iv);
c.setAAD(Buffer.from("aad-data"));
const ct = Buffer.concat([c.update("personal data 個資", "utf8"), c.final()]);
const tag = c.getAuthTag();
console.log("gcm ct", ct.toString("hex"), "tag", tag.toString("hex"));
const d = crypto.createDecipheriv("aes-256-gcm", key, iv);
d.setAAD(Buffer.from("aad-data"));
d.setAuthTag(tag);
console.log("gcm pt", Buffer.concat([d.update(ct), d.final()]).toString("utf8"));

const enc: any = createCipheriv;
const dec: any = createDecipheriv;
const cbcIv = Buffer.alloc(16, 3);
const cbc = enc("aes-256-cbc", key, cbcIv);
const cbcCt = Buffer.concat([cbc.update("detached", "utf8"), cbc.final()]);
const cbcDec = dec("aes-256-cbc", key, cbcIv);
console.log("cbc", cbcCt.toString("hex"), Buffer.concat([cbcDec.update(cbcCt), cbcDec.final()]).toString());

const ns: any = crypto;
const viaCall = ns["Cipheriv"]("aes-256-cbc", key, cbcIv);
console.log("Cipheriv call", Buffer.concat([viaCall.update("detached", "utf8"), viaCall.final()]).equals(cbcCt));

const ecdh: any = createECDH;
const alice = ecdh("prime256v1");
const bob = ns["createECDH"]("prime256v1");
alice.generateKeys();
bob.generateKeys();
console.log("ecdh", alice.computeSecret(bob.getPublicKey()).equals(bob.computeSecret(alice.getPublicKey())));

console.log("subtle", typeof (crypto as any).webcrypto?.subtle);
