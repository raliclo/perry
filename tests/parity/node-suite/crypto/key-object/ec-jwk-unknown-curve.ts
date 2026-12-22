import { createPrivateKey, createPublicKey } from "node:crypto";

for (const [name, create] of [["private", createPrivateKey], ["public", createPublicKey]] as [string, any][]) {
  for (const crv of ["P-999", "p-256", ""]) {
    try {
      create({ key: { kty: "EC", crv, x: "AA", y: "AA", d: "AA" }, format: "jwk" });
      console.log(name, crv, "accepted");
    } catch (error: any) {
      console.log(name, crv, error.name, error.code, error.message);
    }
  }
}
