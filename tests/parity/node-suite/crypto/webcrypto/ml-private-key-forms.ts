// An ML-KEM or ML-DSA private key as OpenSSL writes it by default, with the seed
// and the expanded key: it is the key of its seed, and it is refused when the
// two do not belong together.
import {
  createPrivateKey,
  createPublicKey,
  decapsulate,
  encapsulate,
  sign,
  verify,
  webcrypto,
} from "node:crypto";

// These algorithms warn on Node.
(process as any).emitWarning = () => undefined;

const { subtle } = webcrypto as any;
const hex = (bytes: ArrayBuffer | Uint8Array) => Buffer.from(bytes as any).toString("hex");

// Written by `openssl genpkey -algorithm ML-KEM-512 -outform DER`.
const mlKem512 = `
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
pv4cJBU=
`;
// The same with ML-DSA-44.
const mlDsa44 = `
MIIKPgIBADALBglghkgBZQMEAxEEggoqMIIKJgQggs0ZQ9cw++70t/zo6JSaSGaMpWoNypDlKPErvM8vHUkEggoA6iEQC4ZU5r+h
C1jBiKrr0vn9L4MFYsGb2ZQZXdIUT0OjAKFeC44fTjNx0l17EtETtshFPm8/AE5I/sUmGKrPWJqjnhS17k5BvT1ZvF7Ekx6xq0J8
89fHr7zv5zS5yqfCcTzPoWqoCzyyWlKXWmBjsvXMo7r/auZF78S9QDPv8CsjE4QThgXBQGFKQGZZACTjEm0UkwnRwokMxUSMREqJ
MAQapS0UKWwimFBjlkDKQglUpiSZQCzKNm3SQFASwERQgg2QGGnUtEzMQC3CKGDKNorgMIYJARJjwlDACE4SEQ0BRiHQCG0kJgiB
JmbkFkjYAmLTyIRkJk0YFnBTpGmRRG6LBHAaSFDINkkJSGRDEGZSskhjqC2LOELcgm0SMkEEx01DFkhkwm0YlQxhQgoBwZDKIDHE
sDEKxYzASJGRJG1SomlDGGpExICTxAkLRDIMQmoMKYQLlmAQBTLBlARMIiLkRDHERgWTNElMBIJSJEaYkk0RQQGBQkIARjLBsGVY
pGEYNSGMRhJKuACAQAyYJk2hqGwaMHFaCEEIGG6KKGwKAoFZtjFKIkyJhmXYkgjkADJMgkDkRGWZyCmROGBcllELBQgTA2AZCIoj
EU2YiIzikA2MEEISo4ADEUUTBhKBgEDKtkXbwiCDoAlKxGSEBoocEQmhRE3ENknKsDDYRkZTuFBaqHGDsoUkRyFhBAAgRQwAFYUL
RBEBQCDYQFGJGIwMFXHLIiwTgE2bskQDJWIAxyGKQkBUJFJTtCEShRGBICASEymbNAzglGAgg2FcQGWkhoWRoJESFHGZAGUQQAwS
Q1ARMgYDuIEiGCYhBEiUNpKJRnEDQW5RBAokCI7QFJAgJGTRlIQKRQzhtpASECEaMBIKNQUisQ3akiQhKGbcFilJuCQJhgAhKCnC
MGJUBCIEJm6KFnISyCQaFwJRFHEBNkTJpCCEBDJDSC1YoEnkxjGYpkzLqBCMwjCTJFLEiCGUCGhDEGiUMA7EKHAbNGEIMWAaF4YD
oAQYJmziqHGcQC0bIhLQAiibIi5hIikYKXHREAGYBG7MhlDCGGkghS0auWgClgDKGCoKpJGYCFKhJmqAoiEJRmGAKGGjhg1CBJLB
gHDEwgyDNIQgsglcwIiESBECB2aINE3KliHKEonDiEgaFokJpmzKCGUTOE4KAI2UpGRUyAEcs2HRBGpYgmXZyOMMY+qzYdsQbGo0
/PCmTS9g33HyIHdUYFLI4kyPFztYrW9WRd1YlfV/T4PTg2NZDHZdZsMO9ir6HI9zyoebJEOT/LwvIuZ8mE85D+11taaYDfYi/iJP
HYjgrhqWhDKQJWY8s40JTrowEtz6xOtWnie0ecTOg6Bnk031CutZFU1VWtoyWI3NFyq/palC8LupH4mBphlrIK1YjqgnezJ9PhTl
iv3PeMFKOHFqnwU3UOFpIBU/58VJVQ1OkNlm4+OHYcmhwQXWXCenGSEnVow6zDwS7pDZ6sN8QStig9kidVlxP2mOmcV5Jn2Jb+iv
wgTpKPq18kF28QdCoWv0wv2yePHLOFYMutn0/dcNOg7zcbD/Qno3dilYlJCE1CpTvN2c8teEO88DMboDawdWcq9luUrXc82JS6Su
D98FFyc2N3sXcb1PmhtlbY4hOoFJBexy3AttHhKO8nqGgjUcgo4mqvOngRmCHj+qgsxqeF+3lnBdZ00azNbuOCiZRb3cgPj3Q6/4
82wCq1ggis0YS3k75YV1wTFxpp0/tQ7W1wVD57AM9vXb+jg4DZHr02y8IB/SWJ2VEQnV3GdSFxwtc4+HtJi0S/TEeQpKLnAT9WFT
eO2HH5tZdNGc52ROXXwPPIzPnnKA8OqbmDzmR0OeWES2/9PdIRGIcJf7f1z6G1n3Q7ZbgpRmUaT6Tw/A5lPIRV4YvjohK2HlAW2z
aFXNA3DQNZ50WjV7o/LQeDR+AJACes0wERZ4+wbKX2JY+ijdrBAH9QRVf3awYaHZhQUx8du5Lgyoy6Yg+S7oypNoYBROTkYuiI1B
7E8aciVvfzXIaDOJj5J3fuHpxf0ySL9EREHUOlPp2/uEhiUTe+qa9w2TvMBtEb9Cd5Sjii2bAGtYoRTM5UGqKjwmzsk2u2abtaG4
Ybhcl8MtOcvrjLw53GwAhqkAfVfkJh4oMY9JUFvY/W3/rldyNYezGnAnvIxwFXRI868a1q+IqQ0py2yyCO/+tjPacF0QG4LuZCyc
RdUBBdzChuAwZhnTspEsruzEkPtKX50QPgFkhj4zFG6caYaqhLl8aCh5dsjg//aSdnvGJ6UGfw6Il37W7a1FbxdHgH2atn+Noz8g
bvCAHmcRdtIgFgGwT07bjJL1qQuH/M9zHuAYLQi1cNT9razb8txjh3ibkmC9sJywKSGjWc4GKySwnYxC8VH6Wxx0xh+HwHifm5t6
Kd+WgPVtb1DCF4p4J/cB4hI2Z8FBz9McYH6eF1NWgCm6W3vxMwajbbPYeIFiaE212myVwE1IiRuyln04DOALC+cEkEQAJJLZo40u
pDlWEsFbmcFxHWsIPMJL67GBMSFHAnC2/B6dCua4z5Ur5Dv73ZDWqzt7fz44xLcSH8B+go6w+UC5AlDjRlW8cc1StLYHiaUsTRIR
GlGmuTBkRQeCM1HA+tLS0EvNjlrKHO4ABISztRU9wDNrSXKGH7rJvyYuP/RzCPcfRGXL95ZkAquk+j/SZ4TETE8Y022rhrLi343P
YFIOL3Hv0SWcVtIMfKTPewrR0adHCLvKTI5FPrfPmh+mLc2WEvgdqtWhibuWPRRaFTmXB1PNcWe8OU/SZJuqMGZ2FcyTk4Gl3xbD
nK3mS2TgxDvCrs/ZNOfBAjk9tATXOj4s+ob+emfHj4vF0Wo3yfnnznc7Mnr3roNiUNSkf7aw02nGGzrflHJlIH8V9mAZOZr5H3CW
g0joItY1O4o3TRJXdopcsgQFr83uim3td8Al+qGYwCXhlveDG28AVeoWCqWqjLlvLTyW1gW+dEAxq4sMjSvP9SSYX/C1MX4ab/za
8o8z20OC1CcX5kNas+XI3T+5Da0fNndqkr/uoK1pyBTtlXt8vwbXNqOcZP1ybVDfqSWoAz8NsPzqD0zAHqrVCdfXzuzorNtQ8S8Y
hgBIXBY7oui38F2PSwdRf0njMcWig94vKO/HjjkO1lZTWyTM9XtcOpRzJxDi7Qvt0Pf0C9kVW+bLmYtC0KcPI0iiNufskz3gMBv4
NZa1gmxJCdqkS5wqoO6UPhSI0OONCAcH111PQwgtb0Ps0C7UiW4+T4XwJItveuZGitOa76NA2ZD3ESr/pzozIkjFnFxDkhIl20hd
WLmtdoVRmbvPKnbr9qY7Oaty+4AxNS1mixXeAHaHPknUKWnGtkI/8oGuKHAhgP3o3dyh+q8ButfDCsc1Hjpte05Fxn7UqaDGWMfZ
bg==
`;

async function attempt(label: string, run: () => unknown) {
  try {
    console.log(label, await run());
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message);
  }
}

for (const [name, text, usage, seedLength] of [
  ["ML-KEM-512", mlKem512, "decapsulateBits", 64],
  ["ML-DSA-44", mlDsa44, "sign", 32],
] as [string, string, string, number][]) {
  const both = Buffer.from(text, "base64");
  // The headers of the document, the algorithm and the key, then the one of the seed.
  const seedAt = 30;
  const expandedAt = seedAt + seedLength + 4;
  const importKey = async (der: Uint8Array, algorithm = name, usages = [usage]) => {
    const key = await subtle.importKey("pkcs8", der, algorithm, true, usages);
    return `${key.type} ${key.algorithm.name} ${hex(await subtle.exportKey("pkcs8", key))}`;
  };
  const read = (der: Buffer) => {
    const key = createPrivateKey({ key: der, format: "der", type: "pkcs8" });
    return `${key.asymmetricKeyType} ${hex(key.export({ format: "der", type: "pkcs8" }))}`;
  };

  await attempt(`${name} importKey`, () => importKey(both));
  await attempt(`${name} raw-seed`, async () => {
    const key = await subtle.importKey("pkcs8", both, name, true, [usage]);
    return hex(await subtle.exportKey("raw-seed", key)) ===
      hex(both.subarray(seedAt, seedAt + seedLength));
  });
  await attempt(`${name} bytes after it`, () => importKey(Buffer.concat([both, Buffer.alloc(3)])));
  await attempt(`${name} createPrivateKey`, () => read(both));

  const pem = `-----BEGIN PRIVATE KEY-----\n${text.trim()}\n-----END PRIVATE KEY-----\n`;
  const object = createPrivateKey(pem);
  const publicKey = createPublicKey(pem);
  console.log(name, "PEM", object.export({ format: "pem", type: "pkcs8" }));
  console.log(name, "public", hex(publicKey.export({ format: "der", type: "spki" })).slice(0, 80));
  console.log(name, "equals", object.equals(createPrivateKey(object.export({ format: "pem", type: "pkcs8" }))));
  if (usage === "sign") {
    const data = Buffer.from("message");
    console.log(name, "signs", verify(null, data, publicKey, sign(null, data, object)));
    console.log(name, "signs from text", verify(null, data, publicKey, sign(null, data, pem)));
  } else {
    const { ciphertext, sharedKey } = encapsulate(publicKey) as any;
    console.log(name, "opens", hex(decapsulate(object, ciphertext) as any) === hex(sharedKey));
    const key = await subtle.importKey("pkcs8", both, name, true, [usage]);
    const opened = await subtle.decapsulateBits(name, key, ciphertext);
    console.log(name, "opens in subtle", hex(opened) === hex(sharedKey));
  }

  for (const [label, position] of [
    ["first seed byte", seedAt],
    ["last seed byte", seedAt + seedLength - 1],
    ["first expanded byte", expandedAt],
    ["middle expanded byte", (expandedAt + both.length) >> 1],
    ["last expanded byte", both.length - 1],
  ] as [string, number][]) {
    const changed = Buffer.from(both);
    changed[position] ^= 1;
    await attempt(`${name} ${label}`, () => importKey(changed));
    await attempt(`${name} ${label} createPrivateKey`, () => read(changed));
    const changedPem = `-----BEGIN PRIVATE KEY-----\n${changed.toString("base64")}\n-----END PRIVATE KEY-----\n`;
    await attempt(`${name} ${label} createPublicKey`, () => createPublicKey(changedPem).type);
  }
  await attempt(`${name} truncated`, () => importKey(both.subarray(0, -1)));
  const other = name === "ML-KEM-512" ? "ML-KEM-768" : "ML-DSA-65";
  await attempt(`${name} as ${other}`, () => importKey(both, other));
}
