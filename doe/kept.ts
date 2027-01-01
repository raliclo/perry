// Results of awaited calls that are still alive after the call; run with an exposed gc.
const wait = (): Promise<void> => new Promise<void>((ok) => { setTimeout(ok, 1); });
let freed = 0; const reg = new FinalizationRegistry(() => { freed++; });
async function load(): Promise<any> { await wait(); const o = { rows: [1] }; reg.register(o, 0); return o; }
async function one(): Promise<number> { const r = await load(); return r.rows.length; }
async function main(): Promise<void> { const out: string[] = [];
  for (let i = 1; i <= 200; i++) { await one(); if (i % 20 === 0) { (globalThis as any).gc(); await wait(); (globalThis as any).gc(); await wait(); out.push(i + ':' + (i - freed)); } }
  console.log('kept', out.join(' ')); process.exit(0); }
main();
