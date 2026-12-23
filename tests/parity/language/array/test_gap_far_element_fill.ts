// An element far past an array's store is kept apart from it. The writes that
// follow must still grow the store, keep every value, and take linear time:
// each timed case below ran for a minute or more when every write searched the
// far elements. The bound is loose on purpose.
const N = 1_200_000;
const LIMIT_MS = 20_000;

function timed(name: string, run: () => string): void {
  const start = performance.now();
  const result = run();
  const ms = performance.now() - start;
  console.log(name, result, ms < LIMIT_MS ? 'in time' : 'too slow');
}

function digest(a: any[]): string {
  let sum = 0;
  let holes = 0;
  for (let i = 0; i < a.length; i++) {
    if (i in a) sum += Number(a[i]);
    else holes++;
  }
  return `len=${a.length} sum=${sum} holes=${holes}`;
}

timed('push, then fill', () => {
  const a: number[] = new Array(N);
  a.push(1);
  for (let i = 0; i < N; i++) a[i] = i;
  return digest(a) + ` last=${a[N]}`;
});
timed('far store, then fill', () => {
  const a: any[] = [];
  a[N] = 'x'.length;
  for (let i = 0; i < N; i++) a[i] = i;
  return digest(a) + ` last=${a[N]}`;
});
timed('far store, then push past it', () => {
  const a: any[] = [];
  a[N] = 1;
  for (let i = 0; i < 200_000; i++) a.push(i);
  return `len=${a.length} ${a[N]} ${a[N + 1]} ${a[N + 200_000]} ${0 in a}`;
});
timed('far store, then downwards', () => {
  const a: any[] = [];
  a[N] = 1;
  for (let i = 1; i <= 200_000; i++) a[N - i] = i;
  return `len=${a.length} ${a[N - 1]} ${a[N - 200_000]} ${N - 200_001 in a}`;
});
timed('many named properties', () => {
  const a: any = [1, 2];
  for (let i = 0; i < 200_000; i++) a['k' + i] = i;
  return `${a.length} ${a.k0} ${a.k199999} ${Object.keys(a).length}`;
});

// The growth takes in what it covers, and only that.
{
  const a: any[] = new Array(N);
  a[5000] = 'near';
  a[700_000] = { far: true };
  a[1_100_000] = undefined;
  for (let i = 0; i < 3000; i++) a[i] = i;
  console.log(a[5000], a[700_000].far, 1_100_000 in a, a[1_100_000], 4999 in a, Object.keys(a).slice(-4).join());
  delete a[700_000];
  for (let i = 3000; i < 900_000; i++) if (i !== 5000 && i !== 700_000) a[i] = i;
  console.log(a[5000], 700_000 in a, a[700_000], a[699_999], a[700_001], 1_100_000 in a, a.length);
  a[700_000] = 'again';
  console.log(a[700_000], Object.keys(a).length);
}
// A far element with attributes keeps them when the store passes it.
{
  const a: any[] = new Array(N);
  let writes = 0;
  Object.defineProperty(a, 600_000, { get: () => 'got', set() { writes++; }, enumerable: true, configurable: true });
  Object.defineProperty(a, 600_002, { value: 'fixed', writable: false, enumerable: false, configurable: false });
  for (let i = 0; i < 600_010; i++) {
    try { a[i] = i; } catch (e) { console.log((e as Error).name, i); }
  }
  console.log(a[599_999], a[600_000], a[600_001], a[600_002], a[600_003], writes);
  console.log(JSON.stringify(Object.getOwnPropertyDescriptor(a, 600_002)));
}
// `fill` over a range that covers a far element, and shrinking afterwards.
{
  const a: any[] = new Array(N);
  a[800_000] = 'far';
  a[1_199_999] = 'end';
  a.fill(7, 0, 900_000);
  console.log(a[0], a[800_000], a[899_999], 900_000 in a, a[1_199_999]);
  a.length = 800_001;
  console.log(a.length, a[800_000], a[1_199_999], a.indexOf('end'));
}
// A far element with attributes that no write touches: it reads, lists and
// describes the same before a growth covers it, after it, and after the next one.
{
  const P = 60_000;
  const kinds: Record<string, PropertyDescriptor> = {
    hidden: { value: 'v', writable: true, enumerable: false, configurable: true },
    permanent: { value: 'v', writable: true, enumerable: true, configurable: false },
    readonly: { value: 'v', writable: false, enumerable: true, configurable: true },
    locked: { value: { deep: 1 }, writable: false, enumerable: false, configurable: false },
    getter: { get: () => 'got', enumerable: true, configurable: true },
    hiddenGetter: { get: () => 'got', enumerable: false, configurable: false },
  };
  const look = (a: any[]) => {
    const d: any = Object.getOwnPropertyDescriptor(a, P);
    return [
      JSON.stringify(a[P]), P in a, JSON.stringify(a.slice(P - 1, P + 2)), typeof d.get, JSON.stringify(d),
      Object.keys(a).filter((k) => +k > P - 2 && +k < P + 2).join(),
      Object.getOwnPropertyNames(a).filter((k) => +k > P - 2 && +k < P + 2).join(),
    ].join(' ');
  };
  for (const kind in kinds) {
    const a: any[] = new Array(N);
    Object.defineProperty(a, P, { ...kinds[kind] });
    console.log(kind, 'far', look(a));
    for (let i = P - 3000; i < P - 1; i++) a[i] = i;
    console.log(kind, 'near', look(a));
    for (let i = 0; i < P - 1; i++) a[i] = i;
    for (let i = P + 2; i < P + 10; i++) a[i] = i;
    console.log(kind, 'covered', look(a));
    try { a[P] = 'new'; } catch (e) { console.log((e as Error).name); }
    for (let i = P + 10; i < 4 * P; i++) a[i] = i;
    console.log(kind, 'grown again', look(a));
    try { delete a[P]; } catch (e) { console.log((e as Error).name); }
    console.log(kind, 'deleted', P in a, a[P] === undefined);
  }
  // `fill` and a define grow the store over such elements as well.
  const b: any[] = new Array(N);
  Object.defineProperty(b, P, { ...kinds.hidden });
  b.fill(0, 0, P);
  console.log('fill below', look(b));
  const c: any[] = new Array(N);
  Object.defineProperty(c, 40, { ...kinds.permanent });
  Object.defineProperty(c, 2_000, { ...kinds.readonly });
  for (let i = 0; i < 1_990; i++) if (i !== 40) Object.defineProperty(c, i, { value: i, writable: true, enumerable: true, configurable: true });
  Object.defineProperty(c, 2_990, { value: 1, writable: true, enumerable: true, configurable: true });
  console.log('define', c[40], c[2_000], Object.keys(c).length);
}
