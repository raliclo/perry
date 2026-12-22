// `type` and `format` of KeyObject.export and generateKeyPair: every encoding
// of a key imports as DER again, and one that is not the key's throws.
import * as crypto from "node:crypto";

const c: any = crypto;
const types: [string, any][] = [
  ["rsa", { modulusLength: 1024 }],
  ["ec", { namedCurve: "P-256" }],
  ["ec", { namedCurve: "secp384r1" }],
  ["ed25519", {}],
  ["x25519", {}],
];
function show(label: string, run: () => any) {
  try {
    const value = run();
    console.log(label, Buffer.isBuffer(value) ? "Buffer" : typeof value === "string" ? value.split("\n")[0] : value);
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message);
  }
}
const sides = [
  ["publicKey", ["spki", "pkcs1", "pkcs8", undefined, "nope"]],
  ["privateKey", ["pkcs8", "pkcs1", "sec1", "spki", undefined, 5]],
] as [string, any[]][];

for (const [type, options] of types) {
  const pair = c.generateKeyPairSync(type, options);
  for (const [side, encodings] of sides) {
    const read = side === "publicKey" ? c.createPublicKey : c.createPrivateKey;
    for (const encoding of encodings) {
      const label = `${type} ${side} ${encoding}`;
      show(`${label} pem:`, () => pair[side].export({ type: encoding, format: "pem" }));
      show(`${label} der:`, () => {
        const der = pair[side].export({ type: encoding, format: "der" });
        const pem = pair[side].export({ type: encoding, format: "pem" });
        const body = pem.split("\n").filter((line: string) => !line.startsWith("-")).join("");
        const again = read({ key: der, format: "der", type: encoding });
        return [
          der.toString("base64") === body,
          again.type,
          again.asymmetricKeyType,
          again.export({ type: encoding, format: "der" }).equals(der),
        ].join();
      });
      show(`${label} keygen:`, () => {
        const der = c.generateKeyPairSync(type, { ...options, [`${side}Encoding`]: { type: encoding, format: "der" } })[side];
        const again = read({ key: der, format: "der", type: encoding });
        return [Buffer.isBuffer(der), again.asymmetricKeyType, again.export({ type: encoding, format: "der" }).equals(der)].join();
      });
      show(`${label} keygen pem:`, () =>
        c.generateKeyPairSync(type, { ...options, [`${side}Encoding`]: { type: encoding, format: "pem" } })[side]);
    }
  }
  show(`${type} jwk keygen:`, () => {
    const jwk = c.generateKeyPairSync(type, { ...options, publicKeyEncoding: { format: "jwk" }, privateKeyEncoding: { format: "jwk" } });
    return Object.keys(jwk.publicKey).join() + " " + Object.keys(jwk.privateKey).join();
  });
  const encryption = { cipher: "aes-256-cbc", passphrase: "secret" };
  show(`${type} encrypted der:`, () => {
    const der = pair.privateKey.export({ type: "pkcs8", format: "der", ...encryption });
    const generated = c.generateKeyPairSync(type, { ...options, privateKeyEncoding: { type: "pkcs8", format: "der", ...encryption } }).privateKey;
    const plain = pair.privateKey.export({ type: "pkcs8", format: "der" });
    const open = (key: Buffer) => c.createPrivateKey({ key, format: "der", type: "pkcs8", passphrase: "secret" });
    return [der.includes(plain), open(der).export({ type: "pkcs8", format: "der" }).equals(plain), open(generated).asymmetricKeyType].join();
  });
  if (type === "rsa" || type === "ec") {
    const traditional = type === "rsa" ? "pkcs1" : "sec1";
    show(`${type} encrypted ${traditional} der:`, () => pair.privateKey.export({ type: traditional, format: "der", ...encryption }));
  }
}
show("no options:", () => c.generateKeyPairSync("ed25519").publicKey.export());
