// #15612: a KeyObject held across collections keeps its metadata after the
// collector moves it, and a string allocated where a dead key lived does not
// read as a KeyObject.
import { generateKeyPairSync } from "node:crypto";

const { publicKey, privateKey } = generateKeyPairSync("ed25519");
function mintAndDrop(): string {
  return generateKeyPairSync("ed25519").publicKey.type!;
}
for (let k = 0; k < 50; k++) mintAndDrop();
let strayKeyObjects = 0;
const churn: unknown[] = [];
for (let i = 0; i < 300000; i++) {
  const s: any = ("-----BEGIN PUBLIC KEY-----" + i).slice(0);
  churn.push(s);
  if (churn.length > 2000) churn.length = 0;
  if (s.type !== undefined || s.asymmetricKeyType !== undefined) strayKeyObjects++;
}
console.log("stray key objects", strayKeyObjects);
console.log(publicKey.type, publicKey.asymmetricKeyType);
console.log(privateKey.type, privateKey.asymmetricKeyType);
