// one interpreted operation per mode; the text depends on argv so it cannot be folded
const mode = process.argv[2] || "ser", N = Number(process.argv[3] || "20000");
const bodies: Record<string, string> = {
  empty: "return 1;",
  loop: "for (let i = 0; i < 100; i++) {} return 1;",
  loopv: "for (var i = 0; i < 100; i++) {} return 1;",
  readlocal: "let a = 1; for (var i = 0; i < 100; i++) { a; } return a;",
  readarg: "for (var i = 0; i < 100; i++) { obj; } return 1;",
  assign: "let a = 1; for (var i = 0; i < 100; i++) { a = 2; } return a;",
  prop: "for (var i = 0; i < 100; i++) { obj.name; } return 1;",
  length: "for (var i = 0; i < 100; i++) { obj.length; } return 1;",
  strlit: "for (var i = 0; i < 100; i++) { 'abcdefgh'; } return 1;",
  append: "let s = ''; for (var i = 0; i < 100; i++) { s += 'abcdefgh'; } return s.length;",
  callf: "for (var i = 0; i < 100; i++) { f(1); } return 1;",
  global: "for (var i = 0; i < 100; i++) { Math; } return 1;",
  method: "for (var i = 0; i < 100; i++) { obj.name.charCodeAt(2); } return 1;",
  cond: "for (var i = 0; i < 100; i++) { if (obj === undefined) { return 2; } } return 1;",
  ser: `let json = '{'; let sep = '';
json += sep + '"id":' + f(obj.id); sep = ',';
json += sep + '"name":' + g(obj.name); sep = ',';
json += sep + '"email":' + g(obj.email); sep = ',';
json += sep + '"active":' + (obj.active ? 'true' : 'false'); sep = ',';
const tags = obj.tags; json += ',"tags":[';
for (let i = 0; i < tags.length; i++) { if (i > 0) json += ','; json += g(tags[i]); }
return json + ']}';`,
  route: `var fragment = path.substring(1, 5);
if (fragment.length === 4 && path.charCodeAt(0) === 47 && path.charCodeAt(1) === 117 && path.charCodeAt(2) === 115 && path.charCodeAt(3) === 101) { return handlers[0] } return null;`,
  valid: `let vErrors = null; let errors = 0;
if (errors === 0) { if (obj && typeof obj == "object" && !Array.isArray(obj)) { let missing0;
 if ((obj.id === undefined) && (missing0 = "id")) { return false; } else {
  if (obj.id !== undefined) { let data0 = obj.id; const _errs1 = errors; if (!((typeof data0 == "number") && (!(data0 % 1) && !isNaN(data0)))) { return false; } var valid0 = _errs1 === errors; } else { var valid0 = true; }
  if (valid0) { if (obj.name !== undefined) { const _errs3 = errors; if (typeof obj.name !== "string") { return false; } var valid0 = _errs3 === errors; } else { var valid0 = true; } }
 } } else { return false; } } return errors === 0;`,
};
function f(n: any): string { return "" + n; }
function g(s: string): string { return JSON.stringify(s); }
const src = bodies[mode];
const fn = new Function("obj", "f", "g", "path", "handlers", src) as any;
const user = { id: 42, name: "Ada Lovelace", email: "ada@example.com", active: true, tags: ["admin", "math"], length: 3 };
const hs = [7];
let sum = 0;
for (let i = 0; i < N; i++) { const r = fn(user, f, g, "/user/42", hs); sum += typeof r === "string" ? r.length : Number(r); }
console.log(mode, sum);
