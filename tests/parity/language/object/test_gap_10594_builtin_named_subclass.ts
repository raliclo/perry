// #10594: a class that overrides a Date method. It has a module of its own: a
// class method of that name keeps every call of the name off the ordinary site.
class Stamp extends Date { getTime() { return super.getTime() + 1; } }
function getTime(r: any) { return r.getTime(); }
function toISOString(r: any) { return r.toISOString(); }
for (const r of [new Stamp(10), new Date(10), { getTime: () => "own", toISOString: () => "own" }] as any[]) {
  console.log(getTime(r), toISOString(r));
}
