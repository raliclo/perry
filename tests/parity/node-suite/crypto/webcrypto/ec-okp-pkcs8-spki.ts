// The PKCS#8 and SPKI of EC, Ed25519, Ed448, X25519 and X448 keys: the bytes
// that exportKey gives, their way back through importKey, and what is refused.
import { createPrivateKey, createPublicKey, webcrypto } from "node:crypto";

// The Ed448 and X448 steps warn on Node.
(process as any).emitWarning = () => undefined;

const { subtle } = webcrypto as any;
const hex = (bytes: ArrayBuffer | Uint8Array) => Buffer.from(bytes as any).toString("hex");

/** Below the order of every curve. */
const scalar = (length: number, last: number) => {
  const bytes = Buffer.alloc(length, 7);
  bytes[0] = 0;
  bytes[length - 1] = last;
  return bytes;
};

async function refused(label: string, run: () => Promise<unknown>) {
  try {
    await run();
    console.log(label, "accepted");
  } catch (error: any) {
    console.log(label, error.name, error.message);
  }
}

const keys: [any, number, string, string[], string[]][] = [
  [{ name: "ECDSA", namedCurve: "P-256" }, 32, "", ["sign"], ["verify"]],
  [{ name: "ECDSA", namedCurve: "P-384" }, 48, "", ["sign"], ["verify"]],
  [{ name: "ECDSA", namedCurve: "P-521" }, 66, "", ["sign"], ["verify"]],
  [{ name: "ECDH", namedCurve: "P-256" }, 32, "", ["deriveBits"], []],
  [{ name: "ECDH", namedCurve: "P-384" }, 48, "", ["deriveBits"], []],
  [{ name: "ECDH", namedCurve: "P-521" }, 66, "", ["deriveBits"], []],
  [{ name: "Ed25519" }, 32, "302e020100300506032b657004220420", ["sign"], ["verify"]],
  [{ name: "Ed448" }, 57, "3047020100300506032b6571043b0439", ["sign"], ["verify"]],
  [{ name: "X25519" }, 32, "302e020100300506032b656e04220420", ["deriveBits"], []],
  [{ name: "X448" }, 56, "3046020100300506032b656f043a0438", ["deriveBits"], []],
];

const curveIds: Record<string, string> = {
  "P-256": "06082a8648ce3d030107",
  "P-384": "06052b81040022",
  "P-521": "06052b81040023",
};
const ecId = "06072a8648ce3d0201";

const wrap = (tag: number, ...parts: Buffer[]) => {
  const body = Buffer.concat(parts);
  const length = body.length;
  const head = length < 128 ? [length] : length < 256 ? [0x81, length] : [0x82, length >> 8, length & 255];
  return Buffer.concat([Buffer.from([tag, ...head]), body]);
};
const bytes = (text: string) => Buffer.from(text, "hex");

/** PKCS#8 of an EC scalar, with the parts of its ECPrivateKey after the scalar. */
const ecPkcs8 = (curve: string, secret: Buffer, ...rest: Buffer[]) =>
  wrap(
    0x30,
    bytes("020100"),
    wrap(0x30, bytes(ecId), bytes(curveIds[curve])),
    wrap(0x04, wrap(0x30, bytes("020101"), wrap(0x04, secret), ...rest)),
  );

for (const [algorithm, length, prefix, privateUsages, publicUsages] of keys) {
  const label = algorithm.name + (algorithm.namedCurve ? " " + algorithm.namedCurve : "");
  const secret = scalar(length, 9);
  const document = algorithm.namedCurve
    ? ecPkcs8(algorithm.namedCurve, secret)
    : Buffer.concat([bytes(prefix), secret]);
  const privateKey = await subtle.importKey("pkcs8", document, algorithm, true, privateUsages);
  const spki = Buffer.from(
    await subtle.exportKey("spki", await subtle.getPublicKey(privateKey, publicUsages)),
  );
  const publicKey = await subtle.importKey("spki", spki, algorithm, true, publicUsages);
  console.log(label, privateKey.type, privateKey.usages, publicKey.type, publicKey.usages);

  const exported = await subtle.exportKey("pkcs8", privateKey);
  const exportedPublic = await subtle.exportKey("spki", publicKey);
  console.log(hex(exported));
  console.log(hex(exportedPublic));

  const again = await subtle.importKey("pkcs8", exported, algorithm, true, privateUsages);
  const jwk = await subtle.exportKey("jwk", again);
  console.log(jwk.d === secret.toString("base64url"), jwk.crv, jwk.x);
  const object = createPrivateKey({ key: Buffer.from(exported), format: "der", type: "pkcs8" });
  console.log(object.asymmetricKeyType, hex(object.export({ format: "der", type: "pkcs8" })) === hex(exported));

  if (privateUsages[0] === "sign") {
    const signing = algorithm.name === "ECDSA" ? { name: "ECDSA", hash: "SHA-256" } : algorithm.name;
    const signature = await subtle.sign(signing, again, bytes("0102"));
    const verifying = await subtle.importKey("spki", exportedPublic, algorithm, true, publicUsages);
    console.log(await subtle.verify(signing, verifying, signature, bytes("0102")));
  } else {
    const peer = await subtle.importKey("spki", exportedPublic, algorithm, true, []);
    const shared = await subtle.deriveBits({ name: algorithm.name, public: peer }, again, 256);
    console.log(hex(shared));
  }

  const pair = await subtle.generateKey(algorithm, true, [...privateUsages, ...publicUsages]);
  const generated = await subtle.exportKey("pkcs8", pair.privateKey);
  const generatedPublic = await subtle.exportKey("spki", pair.publicKey);
  console.log(generated.byteLength, generatedPublic.byteLength);
  // Perry has no KeyObject of these two that it can use.
  if (!algorithm.name.endsWith("448")) {
    const derived = createPublicKey(
      createPrivateKey({ key: Buffer.from(generated), format: "der", type: "pkcs8" }),
    ).export({ format: "der", type: "spki" });
    console.log(hex(derived) === hex(generatedPublic));
  }

  const importPrivate = (key: Uint8Array) => () =>
    subtle.importKey("pkcs8", key, algorithm, true, privateUsages);
  const importPublic = (key: Uint8Array) => () =>
    subtle.importKey("spki", key, algorithm, true, publicUsages);
  await refused("raw private bytes", importPrivate(secret));
  await refused("truncated private", importPrivate(new Uint8Array(exported).slice(0, -1)));
  await refused("empty private", importPrivate(new Uint8Array()));
  await refused("public as private", importPrivate(spki));
  await refused("truncated public", importPublic(new Uint8Array(exportedPublic).slice(0, -1)));
  await refused("private as public", importPublic(document));
  await subtle.importKey("spki", spki, algorithm, true, privateUsages)
    .catch((error: any) => console.log("private usage", error.name));
}

const p256 = { name: "ECDSA", namedCurve: "P-256" };
const importP256 = (key: Uint8Array) => () => subtle.importKey("pkcs8", key, p256, true, ["sign"]);
const secret = scalar(32, 9);
const full = async (last: number) => {
  const key = await subtle.importKey("pkcs8", ecPkcs8("P-256", scalar(32, last)), p256, true, ["sign"]);
  return Buffer.from(await subtle.exportKey("pkcs8", key));
};
const mixed = await full(9);
(await full(10)).copy(mixed, mixed.length - 65, mixed.length - 65);
await refused("public key of another scalar", importP256(mixed));
await refused("same curve inside", importP256(ecPkcs8("P-256", secret, wrap(0xa0, bytes(curveIds["P-256"])))));
await refused("other curve inside", importP256(ecPkcs8("P-256", secret, wrap(0xa0, bytes(curveIds["P-384"])))));
await refused("zero scalar", importP256(ecPkcs8("P-256", Buffer.alloc(32))));
await refused("scalar above the order", importP256(ecPkcs8("P-256", Buffer.alloc(32, 255))));
await refused("scalar without its leading zero", importP256(ecPkcs8("P-256", secret.subarray(1))));
await refused("other curve", importP256(ecPkcs8("P-384", scalar(48, 9))));
await refused("Ed25519 key", importP256(Buffer.concat([bytes(keys[6][2]), secret])));
await refused("EC key as Ed25519", () =>
  subtle.importKey("pkcs8", ecPkcs8("P-256", secret), "Ed25519", true, ["sign"]));
await refused("X25519 key as Ed25519", () =>
  subtle.importKey("pkcs8", Buffer.concat([bytes(keys[8][2]), secret]), "Ed25519", true, ["sign"]));
