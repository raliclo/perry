// The groups of a match are read at the search's start first, a run that only
// the subject's start can hold decides a `test` early, a result array is
// written in one pass, and a short decimal text has its own parseInt path.
// Generated programs compare all of them with Node.
let x = 0x9e3779b9;
const rnd = (n: number) => {
  x ^= x << 13;
  x ^= x >>> 17;
  x ^= x << 5;
  return (x >>> 0) % n;
};
const pick = <T>(a: T[]): T => a[rnd(a.length)];
const show = (v: any): string =>
  v === undefined
    ? "U"
    : v === null
      ? "N"
      : Array.isArray(v)
        ? "[" + v.map(show).join() + "]"
        : typeof v === "string"
          ? JSON.stringify(v)
          : Object.is(v, -0)
            ? "-0"
            : String(v);
const result = (m: any) =>
  m === null ? "N" : show([...m]) + "@" + m.index + "/" + m.input.length + Object.keys(m).join();

const atoms = ["a", "b", "-", "\\d", "[ab]", "(a)", "(b|-)", "(\\d+)", "(a*)", "(?:(a)|b)", ".", "(?:a(b)?)", "(\\w)", "$", "(?=a)", "é", "(.)"];
const counts = ["", "", "", "?", "*", "+", "??", "{2}", "{0,1}"];
const units = ["a", "b", "-", "1", "2", " ", "\n", "a", "b", "é", "\u{1F600}", "\ud83d"];
let hash = 0;
for (let i = 0; i < 250; i++) {
  let p = rnd(3) ? "" : "^";
  for (let n = 1 + rnd(4); n > 0; n--) {
    const atom = pick(atoms);
    p += atom + (atom === "$" || atom === "(?=a)" ? "" : pick(counts));
  }
  const flags = pick(["", "", "g", "y", "i", "m", "u", "d"]);
  const re = new RegExp(p, flags);
  for (let k = 0; k < 4; k++) {
    let s = "";
    for (let n = rnd(12); n > 0; n--) s += pick(rnd(3) ? units.slice(0, 9) : units);
    re.lastIndex = pick([0, 0, 1, 99]);
    const out = [result(re.exec(s)), re.lastIndex, re.test(s), re.lastIndex, show(s.replace(re, "<$1$&>"))].join(" ");
    for (let j = 0; j < out.length; j++) hash = (Math.imul(hash, 31) + out.charCodeAt(j)) | 0;
  }
}
console.log("generated", hash);

// lastIndex is converted once and stored as before, also when the first
// characters already rule a match out.
const log: string[] = [];
const index = (n: number): any => ({ valueOf: () => (log.push("v" + n), n) });
for (const flags of ["", "g", "y"]) {
  for (const s of ["2026", "infinity", "-infinity", "", "x".repeat(80), "é"]) {
    const re = new RegExp("^-?infinity$", flags);
    re.lastIndex = index(0);
    const found = re.test(s);
    const after = typeof re.lastIndex === "number" ? String(re.lastIndex) : "kept";
    const frozen = Object.freeze(new RegExp("^-?infinity$", flags));
    let threw = "no";
    try {
      frozen.test(s);
    } catch (e: any) {
      threw = e.name;
    }
    console.log(flags, s.length, found, after, threw, log.splice(0).join());
  }
}

// Results: a capture of the whole subject, long and short pieces, own arrays.
const text = "a subject that is long enough";
for (const re of [/^(.*)$/, /^(\w) (\w+) (.*)$/, /(x)?subject/, /(?<first>\w+) (?<second>\w+)/]) {
  const m: any = re.exec(text);
  const n: any = re.exec(text);
  let whole = m[0];
  whole += "!";
  m[1] += "?";
  m.push("more");
  m.index = "i";
  delete m.input;
  console.log(show([...m]), whole, text, Object.keys(m).join(), result(n), JSON.stringify(n.groups), JSON.stringify(n));
  console.log(n.slice(1).map((v: any) => (v ? v.length : v)), n.concat(["z"]).length, n.indexOf(n[1]));
}
const digits = /(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)?/;
console.log(result(digits.exec("x1234567890123456")), result(digits.exec("123456789012345")));

for (const t of ["0", "007", "08", "12px", "0x1f", "0X1F", "1e3", "123456789012345", "1234567890123456", "", " 5", "-0", "5é", "9_9"]) {
  console.log(t, [10, undefined, 0, 16, 8, 1, null, "10", 10.5].map((r: any) => show(parseInt(t, r))).join(), show(parseInt(t)));
}
