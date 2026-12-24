// The helper that replaces the member is a constructor with TypeScript
// parameter properties. Node only strips types and refuses them, so the
// expected output is committed: that of the same program compiled to JS.
import fs from "node:fs";
import path from "node:path";
import os from "node:os";
import util from "node:util";

const missing = "/perry-no-such-file";

class AfterProperty {
  constructor(private tag: string, m: any) {
    m.existsSync = () => tag;
  }
  name() {
    return this.tag;
  }
}
console.log(new AfterProperty("patched", fs).name(), fs.existsSync(missing));

class Property {
  constructor(public target: any, readonly key: string, private value: any = "default") {
    target[key] = () => value;
  }
}
const property = new Property(path, "basename");
console.log(property.key, property.target === path, path.basename("/a/b"), path.dirname("/a/b"));

class DefaultedProperty {
  constructor(private first: number, protected m: any = {}, private last = 3) {
    m.hostname = () => "host " + first + last;
  }
}
new DefaultedProperty(1, os);
console.log(os.hostname());

// Only the module is written: the argument beside it is not.
const plain: any = {};
new AfterProperty("plain", plain);
console.log(plain.existsSync(), util.format("%s", 1));
