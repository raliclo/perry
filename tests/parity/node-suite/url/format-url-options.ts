// url.format(URL, options): each option drops or changes its own part only, any
// value that is not null or undefined counts as true or false, and the options
// have to be an object.
import url from "node:url";

const full = new URL("https://us%20er:p%40ss@xn--mgba3gch31f.example:8443/p%20a/?q=1&r=%20#h?i@j");
const all: any[] = [
  undefined, null, false, 0, "", {}, { auth: false }, { auth: true }, { auth: 0 }, { auth: null },
  { auth: undefined }, { auth: "" }, { fragment: false }, { fragment: 0 }, { search: false }, { search: "" },
  { unicode: true }, { unicode: 1 }, { unicode: false },
  { auth: false, fragment: false, search: false, unicode: true },
];
for (const options of all) console.log(JSON.stringify(options), url.format(full, options));

const others = [
  "https://user@h/", "https://:pw@h/", "file:///a/b?x#y", "mailto:a@b.c?subject=1", "http://h", "data:text/plain,x@y",
  "http://a:b@[::1]:81/x@y", "http://a:b@[::1]/", "http://a:b@127.0.0.1:81/?@#@", "https://xn--bcher-kva.example/#?",
  "git+ssh://git@h.example/x.git",
];
for (const text of others) {
  const u = new URL(text);
  console.log(url.format(u, { auth: false }), url.format(u, { search: false }), url.format(u, { fragment: false }), url.format(u, { unicode: true }));
}

const wrong: any[] = [1, "x", true, [], () => {}];
for (const options of wrong) {
  try {
    console.log(typeof options, url.format(full, options));
  } catch (error: any) {
    console.log(typeof options, error.name, error.code);
  }
}

class Options { get auth() { return false; } }
console.log("getter", url.format(full, new Options() as any));
console.log("inherited", url.format(full, Object.create({ fragment: false, search: false })));
console.log("unchanged", full.href);
