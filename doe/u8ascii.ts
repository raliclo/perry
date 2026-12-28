// utf8-encode: emscripten-style string -> UTF-8 encode into a module-level heap view, `HEAPU8[p++] = s.charCodeAt(i)`.
// HEAP=view (default, what emscripten glue does): HEAPU8 = new Uint8Array(new ArrayBuffer(16 MiB)).
// HEAP=owned: HEAPU8 = new Uint8Array(16 MiB) (no separate ArrayBuffer), same loop.

const SIZE = 16 * 1024 * 1024;
const HEAPU8 = process.env.HEAP === "owned" ? new Uint8Array(SIZE) : new Uint8Array(new ArrayBuffer(SIZE));

function utf8Encode(s: string, ptr: number): number {
  let p = ptr;
  for (let i = 0; i < s.length; i++) {
    const c = s.charCodeAt(i);
    if (c < 0x80) HEAPU8[p++] = c;
    else if (c < 0x800) { HEAPU8[p++] = 0xc0 | (c >> 6); HEAPU8[p++] = 0x80 | (c & 63); }
    else { HEAPU8[p++] = 0xe0 | (c >> 12); HEAPU8[p++] = 0x80 | ((c >> 6) & 63); HEAPU8[p++] = 0x80 | (c & 63); }
  }
  HEAPU8[p++] = 0;
  return p - ptr;
}

const N = Number(process.argv[2] ?? 300000);
function main(): void {
  const line = "const value = await store.load(\"snapshot\"); // e u - render(value.items[240])";
  let acc = 0;
  for (let i = 0; i < N; i++) acc = (acc + utf8Encode(line, (i & 1023) * 256)) | 0;
  let h = acc;
  for (let i = 0; i < 1024 * 256; i += 97) h = (Math.imul(h, 31) + HEAPU8[i]) | 0;
  console.log("BENCH " + JSON.stringify({ bench: "utf8-encode", check: String(h >>> 0) }));
}
main();
