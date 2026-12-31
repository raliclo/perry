// One inherited read per step, from a prototype whose key list is short and whose last keys came late.
const variant = process.argv[2]; const N = Number(process.argv[3]);
class C0 { a = 1; } class C2 { a = 1; m() { return 1; } n() { return 2; } }
function F(this: any) { this.a = 1; }
const lit: any = {}, lit3: any = { p: 1, q: 2, r: 3 }, cre: any = Object.create({ z: 1 });
class E extends Error {}
const i16: any = Int16Array.prototype;
const iter: any = Object.getPrototypeOf([][Symbol.iterator]());
const protos: Record<string, [any, () => any]> = {
  cls: [C0.prototype, () => new C0()], methods: [C2.prototype, () => new C2()], fn: [(F as any).prototype, () => new (F as any)()],
  lit: [lit, () => Object.create(lit)], lit3: [lit3, () => Object.create(lit3)], created: [cre, () => Object.create(cre)],
  error: [Error.prototype, () => new E("x")], int16: [i16, () => Object.create(i16)], int16view: [i16, () => new Int16Array(2)],
  bool: [Boolean.prototype, () => Object.create(Boolean.prototype)], weakref: [WeakRef.prototype, () => new WeakRef({})],
  iter: [iter, () => [][Symbol.iterator]()], promise: [Promise.prototype, () => Promise.resolve(1)],
};
const [p, birth] = protos[variant]; const late = Number(process.argv[4]);
for (let i = 0; i < late; i++) p["late" + i] = i + 0.5;
const key = "late" + (late - 1);
const objs: any[] = []; for (let i = 0; i < 8; i++) objs.push(birth());
const one = (n: number) => { let a = 0; for (let i = 0; i < n; i++) a += objs[i & 7].late0; return a; };
const three = (n: number) => { let a = 0; for (let i = 0; i < n; i++) a += objs[i & 7].late2; return a; };
console.log(variant, key, (late === 1 ? one : three)(N));
