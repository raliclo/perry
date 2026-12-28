export class Node2 { kind: string; next: Node2 | null; constructor(kind: string, next: Node2 | null) { this.kind = kind; this.next = next; } depth(): number { let n = 0; for (let p: Node2 | null = this; p; p = p.next) n++; return n; } }
export class Guard { constructor() { if (new.target === Guard) throw new TypeError("abstract"); } }
export class Item extends Guard { list: number[]; opts: any; constructor(n: number, opts?: any) { super(); this.list = [n, n + 1]; this.opts = opts || { n }; if (n < 0) throw new RangeError("n"); } }
