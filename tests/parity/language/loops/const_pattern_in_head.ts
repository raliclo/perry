// A name that a `const` pattern declares in a loop head cannot be assigned.
const show = (name: string, run: () => any) => {
  try {
    console.log(name, run());
  } catch (e: any) {
    console.log(name, e.name, e.message.startsWith("Assignment to constant variable"));
  }
};
const list = (value: any): any => [value];

try { for (const [a] of [[1]]) { (a as any) = 6; } console.log("no error"); } catch (e: any) { console.log(e.name); }

show("of array", () => { for (const [a] of list([1])) { (a as any) = 6; } return "no error"; });
show("of object", () => { for (const { a } of list({ a: 1 })) { (a as any) = 6; } return "no error"; });
show("of rest", () => { for (const [...a] of list([1])) { (a as any) = 6; } return "no error"; });
show("of default", () => { for (const [a = 2] of list([])) { (a as any) = 6; } return "no error"; });
show("of nested", () => { for (const { a: { b } } of list({ a: { b: 1 } })) { (b as any)++; } return "no error"; });
show("of map", () => { for (const [, v] of new Map([[1, 2]])) { (v as any) = 6; } return "no error"; });
show("of generator", () => {
  function* pairs(): any { yield [1]; }
  for (const [a] of pairs()) { (a as any) = 6; }
  return "no error";
});
show("of generator, a name", () => {
  function* ones(): any { yield 1; }
  for (const a of ones()) { (a as any) = 6; }
  return "no error";
});
show("in", () => { for (const [a] in { xy: 1 } as any) { (a as any) = 6; } return "no error"; });
show("closure", () => { for (const [a] of list([1])) { (() => { (a as any) = 6; })(); } return "no error"; });
show("pattern target", () => { for (const [a] of list([1])) { [a as any] = [3]; } return "no error"; });
show("classic array", () => { for (const [a] = list(1); ; ) { (a as any) = 6; return "no error"; } });
show("classic object", () => { for (const { a } = { a: 1 }, b = 2; ; ) { (a as any) += b; return "no error"; } });
show("classic name", () => { for (const a = 1; ; ) { (a as any) = 6; return "no error"; } });
show("classic second name", () => { for (const a = 1, b = a; ; ) { (b as any) = 6; return "no error"; } });
show("classic update", () => {
  let runs = 0;
  try { for (const i = 0; i < 3; (i as any)++) runs++; } catch (e: any) { return [runs, e.name].join(); }
  return "no error";
});

show("let", () => { let r = 0; for (let [a] of list([1])) { a = 6; r = a; } return r; });
show("var", () => { let r = 0; for (var [a] of list([1])) { a = 6; r = a; } return r + a; });
show("let object", () => { let r = 0; for (let { a } = { a: 1 }; a < 3; a++) r += a; return r; });
show("shadowed", () => { let a = 1; for (const [a] of list([1])) { let b = a; b = 3; { let a = b; a = 4; } } a = 5; return a; });
(async () => {
  try { for await (const [a] of list([1])) { (a as any) = 6; } console.log("await no error"); } catch (e: any) { console.log("await", e.name); }
  try { for await (const a of list(1)) { (a as any) = 6; } console.log("await no error"); } catch (e: any) { console.log("await", e.name); }
})();
for (const { a } = { a: 1 }; ; ) { try { (a as any) = 6; console.log("no error"); } catch (e: any) { console.log(e.name); } break; }
for (const a = 1; ; ) { try { (a as any) = 6; console.log("no error"); } catch (e: any) { console.log(e.name); } break; }
