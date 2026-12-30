// unit KIND N: N operations of one kind on promises, for counting. / 重複 N 次同一種操作，用於計數
class P<T> extends Promise<T> {}
class Q extends P<any> { tag = 1; }
const what = process.argv[2] as string, n = Number(process.argv[3]);
let sink: any = 0, sum = 0;
const ex = (r: any) => r(1), id = (v: any) => v, box = { v: 1 }, exo = (r: any) => r(box);
async function retP(): Promise<any> { return P.resolve(1); }
async function main() {
  let i = 0;
  switch (what) {
    case "newPlain": for (; i < n; i++) sink = new Promise(ex); break;
    case "newP": for (; i < n; i++) sink = new P(ex); break;
    case "newQ": for (; i < n; i++) sink = new Q(ex); break;
    case "resolveP": for (; i < n; i++) sink = P.resolve(i); break;
    case "awaitPlain": { const p = Promise.resolve(1); for (; i < n; i++) sum += await p; break; }
    case "awaitP": { const p = P.resolve(1); for (; i < n; i++) sum += await p; break; }
    case "awaitPobj": { const p = new P(exo); for (; i < n; i++) sum += (await p as any).v; break; }
    case "awaitQ": { const p = new Q(ex); for (; i < n; i++) sum += await p; break; }
    case "awaitResolveP": for (; i < n; i++) sum += await P.resolve(i); break;
    case "awaitNewP": for (; i < n; i++) sum += await new P<number>(ex); break;
    case "awaitPending": for (; i < n; i++) { let f: any; const p = new P<number>((r: any) => { f = r; }); queueMicrotask(() => f(1)); sum += await p; } break;
    case "thenPlain": { const p = Promise.resolve(1); for (; i < n; i++) { sink = p.then(id); if ((i & 255) === 0) await 0; } break; }
    case "thenP": { const p = P.resolve(1); for (; i < n; i++) { sink = p.then(id); if ((i & 255) === 0) await 0; } break; }
    case "awaitThenP": { const p = P.resolve(1); for (; i < n; i++) sum += await p.then(id); break; }
    case "asyncRetP": for (; i < n; i++) sum += await retP(); break;
    case "allP": { const p = P.resolve(1); for (; i < n; i++) sum += (await Promise.all([p, p]))[1]; break; }
    // Never uses a promise in the loop. / 迴圈內不使用 promise
    case "never": { const m: any = {}; for (; i < n; i++) { const o = { x: i, y: [i] }; m[i & 63] = o; sum += o.y[0] + `${i}`.length + (m[i & 31]?.x ?? 0); } break; }
    default: throw new Error(what);
  }
}
await main();
console.log(what, sum, sink instanceof Promise);
