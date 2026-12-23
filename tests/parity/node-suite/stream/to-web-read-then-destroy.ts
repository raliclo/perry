// A read of Readable.toWeb() that waits when the source is destroyed rejects,
// in a program that names no web stream class.
import { PassThrough, Readable } from "node:stream";

for (const error of [new Error("boom"), undefined]) {
  const source = new PassThrough();
  const reader = Readable.toWeb(source).getReader();
  const read = reader.read().then(
    () => "resolved",
    (reason: any) => `${reason.name}: ${reason.message}`,
  );
  await new Promise((resolve) => setTimeout(resolve, 5));
  source.destroy(error);
  console.log(await read);
}
process.exit(0);
