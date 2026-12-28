export abstract class Shape { id: number; hits = 0; constructor(id: number) { this.id = id; } abstract area(): number; hit() { this.hits++; return this.hits; } }
export class Rect extends Shape { w: number; h: number; constructor(id: number, w: number, h: number) { super(id); this.w = w; this.h = h; } area() { return this.w * this.h; } }
export class Circle extends Shape { r = 1; constructor(id: number, r: number) { super(id); this.r = r; } area() { return 3 * this.r * this.r; } }
export class Node2 { left: Node2 | null = null; right: Node2 | null = null; key: number; val: Shape; constructor(k: number, v: Shape) { this.key = k; this.val = v; } }
export class Tree { root: Node2 | null = null; size = 0;
  add(k: number, v: Shape) { const n = new Node2(k, v); this.size++; if (!this.root) { this.root = n; return; } let c = this.root; for (;;) { if (k < c.key) { if (!c.left) { c.left = n; return; } c = c.left; } else { if (!c.right) { c.right = n; return; } c = c.right; } } }
  sum(): number { let t = 0; const st: Node2[] = this.root ? [this.root] : []; while (st.length) { const n = st.pop()!; t += n.val.area() + n.val.hit(); if (n.left) st.push(n.left); if (n.right) st.push(n.right); } return t; } }
