// generateKeyPairSync("ec") with JWK encodings generates a key on the named
// curve, and P-384 / P-521 JWKs import and export like P-256 ones (#17156).
import * as crypto from "node:crypto";
import { Buffer } from "node:buffer";

const data = Buffer.from("ec wide curve jwk");

for (const namedCurve of ["prime256v1", "secp384r1", "secp521r1"]) {
  const pair = crypto.generateKeyPairSync("ec", {
    namedCurve,
    publicKeyEncoding: { format: "jwk" },
    privateKeyEncoding: { format: "jwk" },
  } as any) as any;
  const priv = pair.privateKey;
  const pub = pair.publicKey;
  console.log(namedCurve, "private", priv.kty, priv.crv, priv.x.length, priv.y.length, priv.d.length);
  console.log(namedCurve, "public", pub.kty, pub.crv, pub.x === priv.x, pub.y === priv.y, "d" in pub);

  const privateKey = crypto.createPrivateKey({ key: priv, format: "jwk" });
  const publicKey = crypto.createPublicKey({ key: pub, format: "jwk" });
  const derived = crypto.createPublicKey({ key: priv, format: "jwk" });
  console.log(namedCurve, "imported", privateKey.asymmetricKeyType,
    (privateKey.asymmetricKeyDetails as any)?.namedCurve,
    (publicKey.asymmetricKeyDetails as any)?.namedCurve);

  const signature = crypto.sign("sha256", data, privateKey);
  console.log(namedCurve, "verify", crypto.verify("sha256", data, publicKey, signature),
    crypto.verify("sha256", data, derived, signature));

  const exported: any = privateKey.export({ format: "jwk" });
  console.log(namedCurve, "export round trip", JSON.stringify(exported) === JSON.stringify(priv));
  const exportedPublic: any = publicKey.export({ format: "jwk" });
  console.log(namedCurve, "export public", JSON.stringify(exportedPublic) === JSON.stringify(pub));
}

for (const namedCurve of ["secp384r1", "secp521r1"]) {
  const pair = crypto.generateKeyPairSync("ec", { namedCurve });
  const jwk: any = pair.privateKey.export({ format: "jwk" });
  console.log(namedCurve, "keyobject export", jwk.crv, Object.keys(jwk).join(","));
}
