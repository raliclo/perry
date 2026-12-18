// #17158: `encoding: "buffer"` makes Dirent.name a Buffer in the sync, callback and promise forms.
import * as fs from "node:fs";

const ROOT = "/tmp/perry_node_suite_fs_dirent_buffer";
try { fs.rmSync(ROOT, { recursive: true, force: true }); } catch (_e) {}
fs.mkdirSync(ROOT + "/dir", { recursive: true });
fs.writeFileSync(ROOT + "/dir/file.txt", "f");
const opts = { withFileTypes: true, encoding: "buffer" } as any;
const show = (label: string, list: any[]) =>
  console.log(label, list.map((d) => `${Buffer.isBuffer(d.name)}:${d.name.toString()}`).sort().join(","));
show("sync", fs.readdirSync(ROOT, opts) as any[]);
show("recursive", fs.readdirSync(ROOT, { ...opts, recursive: true }) as any[]);
show("string", fs.readdirSync(ROOT, { withFileTypes: true }) as any[]);
fs.readdir(ROOT, opts, (_e: any, list: any) => {
  show("callback", list);
  fs.promises.readdir(ROOT, opts).then((l: any) => show("promise", l));
});
