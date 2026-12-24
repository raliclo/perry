// A string written to a fs.WriteStream is read in the encoding of the call,
// of setDefaultEncoding(), or of the `encoding` option.
import { once } from "node:events";
import { createWriteStream, existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const dir = mkdtempSync(join(tmpdir(), "perry-encoding-"));
const path = join(dir, "file");
const attempt = (label: string, run: () => unknown) => {
  try {
    console.log(label, run());
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message);
  }
};
const written = async (options: any, use: (stream: any) => void) => {
  const stream = createWriteStream(path, options);
  use(stream);
  await once(stream, "close");
  return readFileSync(path).toString("hex");
};

console.log("write:", await written(undefined, (stream) => {
  stream.write("6b65", "hex");
  stream.write("aGk=", "base64");
  stream.write("\u00e9", "latin1");
  stream.write("\u00e9");
  stream.write(Buffer.from("b"), "buffer");
  stream.end("6162", "HEX");
}));
console.log("default:", await written(undefined, (stream) => {
  attempt("returns the stream:", () => stream.setDefaultEncoding("hex") === stream);
  stream.write("6b65");
  stream.write("6b65", "utf8");
  stream.write("6b65", () => {});
  stream.end("6162");
}));
console.log("option:", await written({ encoding: "hex" }, (stream) => stream.end("6b65")));
console.log("option text:", await written("base64", (stream) => stream.end("aGk=")));
console.log("refused:", await written(undefined, (stream) => {
  attempt("write:", () => stream.write("a", "nope"));
  attempt("write bytes:", () => stream.write(Buffer.from("a"), "nope"));
  attempt("end:", () => stream.end("a", "nope"));
  attempt("set:", () => stream.setDefaultEncoding("nope"));
  stream.end("ok");
}));
rmSync(path);
attempt("bad option:", () => createWriteStream(path, { encoding: "nope" as any }));
console.log("file made:", existsSync(path));
rmSync(dir, { recursive: true, force: true });
