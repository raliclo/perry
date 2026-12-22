// createDiffieHellman and getDiffieHellman refuse arguments instead of
// falling back to another prime or generator.
import * as crypto from "node:crypto";

const create: any = crypto.createDiffieHellman;
const prime = crypto.getDiffieHellman("modp1").getPrime();
const hex = prime.toString("hex");
function show(label: string, run: () => any) {
  try {
    const dh = run();
    console.log(label, dh.getPrime().length, dh.getGenerator("hex"));
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message, Object.keys(error).join());
  }
}

const primes: [string, any][] = [
  ["undefined", undefined], ["null", null], ["object", {}], ["boolean", true], ["bigint", 5n],
  ["1.5", 1.5], ["NaN", NaN], ["2 ** 31", 2 ** 31], ["-1", -1], ["0", 0], ["1", 1], ["2", 2], ["511", 511], ["10001", 10001],
  ["empty", Buffer.alloc(0)], ["zero", Buffer.alloc(3)], ["one byte", Buffer.from([23])], ["leading zero", Buffer.from([0, 23])],
  ["string", "x"], ["Uint8Array", new Uint8Array(prime)], ["ArrayBuffer", new Uint8Array(prime).buffer],
  ["DataView", new DataView(new Uint8Array(prime).buffer)],
];
for (const [label, value] of primes) show(`prime ${label}:`, () => create(value));
show("no arguments:", () => create());

const generators: [string, any][] = [
  ["undefined", undefined], ["null", null], ["0", 0], ["NaN", NaN], ["2", 2], ["5", 5], ["300", 300],
  ["1", 1], ["-1", -1], ["1.5", 1.5], ["2 ** 31", 2 ** 31], ["bigint", 2n], ["object", {}], ["true", true],
  ["string", "2"], ["Buffer 5", Buffer.from([5])], ["Buffer 0 5", Buffer.from([0, 5])], ["Buffer 0", Buffer.from([0])],
  ["Buffer 1", Buffer.from([1])], ["empty", Buffer.alloc(0)], ["Uint8Array", new Uint8Array([5])],
  ["ArrayBuffer", new Uint8Array([5]).buffer],
];
for (const [label, value] of generators) {
  show(`generator ${label}:`, () => create(prime, value));
  show(`encoded prime, generator ${label}:`, () => create(hex, "hex", value));
}
show("size, generator Buffer:", () => create(512, Buffer.from([2])));
show("size, generator string:", () => create(512, "2"));

show("generator hex:", () => create(prime, "05", "hex"));
show("generator base64:", () => create(prime, "BQ==", "base64"));
show("both encoded:", () => create(hex, "hex", "05", "hex"));
show("generator utf8:", () => create(hex, "hex", "05"));
show("encoding beside numbers:", () => create(hex, "hex", 5, "hex"));
show("upper case:", () => create(hex, "HEX"));
show("latin1:", () => create(prime.toString("latin1"), "latin1", "\u0005", "latin1"));
show("buffer encoding:", () => create(prime, "buffer", 5));
show("unknown generator encoding:", () => create(prime, "05", "nope"));
show("unknown name is a generator:", () => create(prime, "nope"));
show("constructor:", () => new (crypto as any).DiffieHellman(hex, "hex", "05", "hex"));
show("by value:", () => [create][0](hex, "hex", "05", "hex"));

for (const bits of [512, 600]) {
  for (const generator of [undefined, 2, 5]) {
    const dh = create(bits, generator);
    const peer = create(dh.getPrime(), dh.getGenerator());
    const [a, b] = [dh.generateKeys(), peer.generateKeys()];
    console.log("generated", bits, generator, dh.getPrime().length, dh.getPrime()[0] >> ((bits - 1) % 8), dh.computeSecret(b).equals(peer.computeSecret(a)));
  }
}

const group: any = crypto.getDiffieHellman;
for (const name of ["modp1", "modp2", "modp5", "modp14", "modp15", "modp16", "modp17", "modp18", "MODP5"]) {
  console.log(name, group(name).getPrime().length, crypto.createHash("sha256").update(group(name).getPrime()).digest("hex"), group(name).getGenerator("hex"));
}
for (const name of ["modp3", "", undefined, null, 5, {}]) {
  show(`group ${JSON.stringify(name)}:`, () => group(name));
  show(`DiffieHellmanGroup ${JSON.stringify(name)}:`, () => new (crypto as any).DiffieHellmanGroup(name));
}
