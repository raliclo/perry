// No database, no library. MODE=wrap: the rows live in an async function that is awaited. MODE=flat: the same work in the loop itself.
const wait = (): Promise<void> => new Promise<void>((ok) => { setTimeout(ok, 1); });
function make(): any[] { const a: any[] = []; for (let g = 1; g <= 10000; g++) a.push({ id: g, big: String(g * 7), name: 'customer name ' + g, amount: (g * 1.25).toFixed(2), active: g % 2 === 0, at: new Date(1798732800000 + g), day: new Date(1798732800000), note: 'note ' + g }); return a; }
async function load(): Promise<{ rows: any[] }> { await wait(); return { rows: make() }; }
async function one(): Promise<number> { const r = await load(); return JSON.stringify(r.rows).length; }
async function oneRet(): Promise<any> { const r = await load(); return { n: JSON.stringify(r.rows).length }; }
async function oneNoJson(): Promise<number> { const r = await load(); return r.rows.length; }
async function oneClear(): Promise<number> { const r = await load(); const n = JSON.stringify(r.rows).length; r.rows.length = 0; return n; }
async function oneNull(): Promise<number> { let r: any = await load(); const n = JSON.stringify(r.rows).length; r = null; return n; }
async function oneLate(): Promise<number> { const r = await load(); const n = JSON.stringify(r.rows).length; await wait(); return n; }
async function oneSync(): Promise<number> { const r = { rows: make() }; return JSON.stringify(r.rows).length; }
const g0: any = (globalThis as any).gc;
async function main(): Promise<void> { const wrap = process.env.MODE === 'wrap'; let len = 0, peak = 0; const curve: string[] = [];
  for (let i = 1; i <= 140; i++) { const M = process.env.MODE;
    if (M === 'wrap' || M === 'wrapgc') len = await one(); else if (M === 'ret') len = (await oneRet()).n; else if (M === 'nojson') len = await oneNoJson(); else if (M === 'clear') len = await oneClear(); else if (M === 'null') len = await oneNull(); else if (M === 'late') len = await oneLate(); else if (M === 'sync') len = await oneSync(); else { const r = await load(); len = JSON.stringify(r.rows).length; } if (M === 'wrapgc' && i % 10 === 0) g0(); const m = process.memoryUsage(); if (m.rss > peak) peak = m.rss; if (i % 20 === 0) curve.push((m.rss / 1048576).toFixed(0) + '/' + (m.heapUsed / 1048576).toFixed(0)); }
  console.log('peak ' + (peak / 1048576).toFixed(0) + ' len ' + len + ' ' + curve.join(' ')); process.exit(0); }
main();
