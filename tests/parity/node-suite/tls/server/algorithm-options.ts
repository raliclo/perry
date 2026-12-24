// `ciphers`, `sigalgs` and `ecdhCurve` of a server refuse the clients that
// offer nothing of what they allow. The clients are ClientHellos written here,
// each with one cipher suite, group and signature algorithm.
import * as http2 from "node:http2";
import * as https from "node:https";
import * as net from "node:net";
import * as tls from "node:tls";
import { readFileSync } from "node:fs";

const fixture = "tests/parity/node-suite/tls/fixtures/localhost-";
const material = { key: readFileSync(fixture + "key.pem"), cert: readFileSync(fixture + "cert.pem") };

const u16 = (n: number) => Buffer.from([n >> 8, n & 255]);
const sized = (body: Buffer) => Buffer.concat([u16(body.length), body]);
const extension = (type: number, body: Buffer) => Buffer.concat([u16(type), sized(body)]);

const X25519 = 0x001d, P384 = 0x0018;
const PSS256 = 0x0804, PSS512 = 0x0806, PKCS256 = 0x0401;
const AES128 = 0xc02f, AES256 = 0xc030, NEW128 = 0x1301, NEW256 = 0x1302;

function hello(suite: number, group = X25519, scheme = PSS256): Buffer {
  const extensions = [
    extension(10, sized(u16(group))),
    extension(11, Buffer.from([1, 0])),
    extension(13, sized(u16(scheme))),
  ];
  if (suite >> 8 === 0x13) {
    // The base point is a valid share; without one the server asks for it.
    const share = Buffer.concat([u16(X25519), sized(Buffer.concat([Buffer.from([9]), Buffer.alloc(31)]))]);
    extensions.push(extension(43, Buffer.from([2, 3, 4])));
    extensions.push(extension(51, sized(group === X25519 ? share : Buffer.alloc(0))));
  }
  const body = Buffer.concat([
    u16(0x0303), Buffer.alloc(32, 7), Buffer.from([0]),
    sized(u16(suite)), Buffer.from([1, 0]), sized(Buffer.concat(extensions)),
  ]);
  const message = Buffer.concat([Buffer.from([1, 0]), sized(body)]);
  return Buffer.concat([Buffer.from([22, 3, 1]), sized(message)]);
}

const offer = (port: number, bytes: Buffer) =>
  new Promise<string>((done) => {
    const socket = net.connect(port, "127.0.0.1", () => socket.write(bytes));
    socket.on("data", (answer: Buffer) => {
      done(answer[0] === 22 ? "accepted" : "refused");
      socket.destroy();
    });
    socket.on("error", () => done("refused"));
    socket.on("close", () => done("refused"));
  });

const servers: [string, (options: any) => any][] = [
  ["tls", (options) => tls.createServer(options)],
  ["https", (options) => https.createServer(options)],
  ["http2", (options) => http2.createSecureServer(options)],
];

const cases: [any, [string, Buffer][]][] = [
  [{}, [["TLS 1.2", hello(AES128)], ["TLS 1.3", hello(NEW128)]]],
  [{ ciphers: "ECDHE-RSA-AES256-GCM-SHA384" }, [
    ["AES256", hello(AES256)], ["AES128", hello(AES128)], ["TLS 1.3", hello(NEW128)],
  ]],
  [{ ciphers: "HIGH:!AES128:!aNULL" }, [["AES256", hello(AES256)], ["AES128", hello(AES128)]]],
  [{ ciphers: "ECDHE+AESGCM:-AES256" }, [["AES256", hello(AES256)], ["AES128", hello(AES128)]]],
  [{ ciphers: "TLS_AES_256_GCM_SHA384" }, [
    ["TLS 1.3 AES256", hello(NEW256)], ["TLS 1.3 AES128", hello(NEW128)], ["TLS 1.2", hello(AES256)],
  ]],
  [{ ciphers: "DEFAULT@SECLEVEL=0" }, [["TLS 1.2", hello(AES128)], ["TLS 1.3", hello(NEW128)]]],
  [{ ciphers: tls.DEFAULT_CIPHERS }, [["TLS 1.2", hello(AES128)], ["TLS 1.3", hello(NEW128)]]],
  [{ sigalgs: "RSA+SHA256:ECDSA+SHA224:mldsa65" }, [
    ["TLS 1.2 pkcs1", hello(AES128, X25519, PKCS256)], ["TLS 1.2 pss", hello(AES128)],
  ]],
  [{ sigalgs: "rsa_pss_rsae_sha512" }, [
    ["sha512", hello(NEW128, X25519, PSS512)], ["sha256", hello(NEW128)], ["TLS 1.2 sha256", hello(AES128)],
  ]],
  [{ sigalgs: "RSA+SHA256" }, [
    ["TLS 1.2 pkcs1", hello(AES128, X25519, PKCS256)], ["TLS 1.2 pss", hello(AES128)], ["TLS 1.3", hello(NEW128)],
  ]],
  [{ ecdhCurve: "P-384" }, [["P-384", hello(NEW128, P384)], ["X25519", hello(NEW128)]]],
  [{ ecdhCurve: "secp384r1:X25519" }, [["P-384", hello(NEW128, P384)], ["X25519", hello(NEW128)]]],
  [{ ecdhCurve: "brainpoolP256r1:P-384" }, [["P-384", hello(NEW128, P384)], ["X25519", hello(NEW128)]]],
  [{ ecdhCurve: "DEFAULT:-X25519" }, [["P-384", hello(NEW128, P384)], ["X25519", hello(NEW128)]]],
  [{ ecdhCurve: "auto" }, [["P-384", hello(NEW128, P384)], ["X25519", hello(NEW128)]]],
];

for (const [name, create] of servers) {
  for (const [options, clients] of cases) {
    const server = create({ ...material, ...options });
    server.on("tlsClientError", () => {});
    await new Promise<void>((done) => server.listen(0, "127.0.0.1", () => done()));
    for (const [client, bytes] of clients) {
      console.log(name, JSON.stringify(options), client, await offer(server.address().port, bytes));
    }
    server.close();
  }
}

for (const options of [
  { ciphers: "FOO" }, { ciphers: "TLS_FOO" }, { ciphers: "@SECLEVEL=0" }, { ecdhCurve: "X25519:nope" }, { sigalgs: "" },
] as any[]) {
  try {
    tls.createServer({ ...material, ...options });
    console.log(JSON.stringify(options), "no error");
  } catch (error: any) {
    console.log(JSON.stringify(options), error.name, error.code, error.message);
  }
}
