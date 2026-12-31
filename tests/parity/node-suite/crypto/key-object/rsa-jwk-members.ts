// An RSA JWK with a `d` needs `p`, `q`, `dp`, `dq` and `qi`, and `p` times `q` must
// be `n`, also when it is read as a public key.
import { createPrivateKey, createPublicKey, generateKeyPairSync, sign, verify } from "node:crypto";

const make = () => generateKeyPairSync("rsa", { modulusLength: 1024 });
const { publicKey, privateKey } = make();
const jwk: any = privateKey.export({ format: "jwk" });
const other: any = make().privateKey.export({ format: "jwk" });

function attempt(label: string, change: any): void {
  const key = { ...jwk, ...change };
  try {
    const made = createPrivateKey({ key, format: "jwk" });
    console.log(label, "private", verify("sha256", Buffer.from("a"), publicKey, sign("sha256", Buffer.from("a"), made)));
  } catch (error: any) {
    console.log(label, "private", error.name, error.code, error.message);
  }
  try {
    console.log(label, "public", createPublicKey({ key, format: "jwk" }).equals(publicKey));
  } catch (error: any) {
    console.log(label, "public", error.name, error.code, error.message);
  }
}

attempt("unchanged", {});
for (const name of ["d", "p", "q", "dp", "dq", "qi"]) {
  attempt(`${name} missing`, { [name]: undefined });
  attempt(`${name} null`, { [name]: null });
  attempt(`${name} a number`, { [name]: 1 });
}
for (const name of ["p", "q", "n"]) attempt(`${name} of another key`, { [name]: other[name] });
attempt("p and q of another key", { p: other.p, q: other.q });
attempt("p and q swapped", { p: jwk.q, q: jwk.p, dp: jwk.dq, dq: jwk.dp });
attempt("dp of another key", { dp: other.dp });
attempt("only n and e", { d: undefined, p: undefined, q: undefined, dp: undefined, dq: undefined, qi: undefined });

const padded = (text: string) => Buffer.from(text, "base64url").toString("base64");
attempt("p and q in base64 with padding", { p: padded(jwk.p), q: padded(jwk.q) });
attempt("p with other characters", { p: `*${jwk.p}\n` });

// Each member is read once.
for (const create of [createPrivateKey, createPublicKey]) {
  const reads: string[] = [];
  const key: any = { kty: "RSA" };
  for (const name of ["n", "e", "d", "p", "q", "dp", "dq", "qi"]) {
    Object.defineProperty(key, name, { enumerable: true, get: () => (reads.push(name), jwk[name]) });
  }
  create({ key, format: "jwk" });
  console.log(create.name, reads.join());
}
