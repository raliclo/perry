// An exported binding of a Blob or File from `node:buffer` calls the methods
// its prototype holds; without arguments they returned the function itself.
import { Blob, Blob as Data, File } from "node:buffer";
export const direct = new Blob(["ab"]);
export const aliased = new Data(["cd"]);
export let named = new File(["ef"], "n.txt");
export const awaited = await new Blob(["gh"]);
console.log(await direct.text(), await aliased.text(), await named.text(), await awaited.text());
console.log((await direct.arrayBuffer()).byteLength, (await named.bytes()).length, named.name);
