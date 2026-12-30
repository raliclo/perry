// Reconstructed from the second table of #17663: a chain of classes, each constructor stores one field.
// level n = n ancestors; "one" = all classes in this file, "per" = one file per class.
import { C1 } from "./chain/c1.ts";
import { C4 } from "./chain/c4.ts";
import { C8 } from "./chain/c8.ts";
import { C16 } from "./chain/c16.ts";
class L0 { f0: any; constructor(x: number) { this.f0 = x; } }
class L1 extends L0 { f1: any; constructor(x: number) { super(x); this.f1 = x; } }
class L2 extends L1 { f2: any; constructor(x: number) { super(x); this.f2 = x; } }
class L3 extends L2 { f3: any; constructor(x: number) { super(x); this.f3 = x; } }
class L4 extends L3 { f4: any; constructor(x: number) { super(x); this.f4 = x; } }
class L5 extends L4 { f5: any; constructor(x: number) { super(x); this.f5 = x; } }
class L6 extends L5 { f6: any; constructor(x: number) { super(x); this.f6 = x; } }
class L7 extends L6 { f7: any; constructor(x: number) { super(x); this.f7 = x; } }
class L8 extends L7 { f8: any; constructor(x: number) { super(x); this.f8 = x; } }
class L9 extends L8 { f9: any; constructor(x: number) { super(x); this.f9 = x; } }
class L10 extends L9 { f10: any; constructor(x: number) { super(x); this.f10 = x; } }
class L11 extends L10 { f11: any; constructor(x: number) { super(x); this.f11 = x; } }
class L12 extends L11 { f12: any; constructor(x: number) { super(x); this.f12 = x; } }
class L13 extends L12 { f13: any; constructor(x: number) { super(x); this.f13 = x; } }
class L14 extends L13 { f14: any; constructor(x: number) { super(x); this.f14 = x; } }
class L15 extends L14 { f15: any; constructor(x: number) { super(x); this.f15 = x; } }
class L16 extends L15 { f16: any; constructor(x: number) { super(x); this.f16 = x; } }
const variant = process.argv[2] || "one16"; const N = Number(process.argv[3] || "1000000");
let keep: any = null;
function run(n: number): number {
  let s = 0;
  if (variant === "one1") for (let i = 0; i < n; i++) { const o = new L1(i & 1023); if ((i & 4095) === 0) keep = o; s += o.f1; }
  if (variant === "one4") for (let i = 0; i < n; i++) { const o = new L4(i & 1023); if ((i & 4095) === 0) keep = o; s += o.f4; }
  if (variant === "one8") for (let i = 0; i < n; i++) { const o = new L8(i & 1023); if ((i & 4095) === 0) keep = o; s += o.f8; }
  if (variant === "one16") for (let i = 0; i < n; i++) { const o = new L16(i & 1023); if ((i & 4095) === 0) keep = o; s += o.f16; }
  if (variant === "per1") for (let i = 0; i < n; i++) { const o = new C1(i & 1023); if ((i & 4095) === 0) keep = o; s += o.f1; }
  if (variant === "per4") for (let i = 0; i < n; i++) { const o = new C4(i & 1023); if ((i & 4095) === 0) keep = o; s += o.f4; }
  if (variant === "per8") for (let i = 0; i < n; i++) { const o = new C8(i & 1023); if ((i & 4095) === 0) keep = o; s += o.f8; }
  if (variant === "per16") for (let i = 0; i < n; i++) { const o = new C16(i & 1023); if ((i & 4095) === 0) keep = o; s += o.f16; }
  return s + (keep.f0 === undefined ? 1 : 0);
}
run(N / 5 | 0); const t0 = performance.now(); const cs = run(N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
