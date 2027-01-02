// The wide query of bench/workloads.ts with one column type at a time, and the steps of a row without a server.
// bench-types KIND CALLS ROWS: KIND is mixed, int8, numeric, text, bool, pg (the pg entry, 8 columns), or steps. Prints name, median ms, CPU ms per call.
import { connect, Decimal } from '../src/index';
import { decodeDataRow } from '../src/protocol/decoder';
import pg from '../src/pg/index';
import { databaseUrl } from './env';

const PG = "g as id, (g*7)::bigint as big, 'customer name '||g as name, (g*1.25)::numeric(12,2) as amount, "
    + "g%2=0 as active, now() as at, current_date as day, 'note '||g as note";

const ROWS = 1000;
const TYPES = ['int8', 'text', 'numeric', 'bool'];

function columns(kind: string): string {
    const out: string[] = [];
    for (let i = 0; i < 20; i++) {
        const t = kind === 'mixed' ? TYPES[i % 4] : kind;
        if (t === 'int8') out.push(`(n * ${i + 1})::int8 AS c${i}`);
        else if (t === 'text') out.push(`('row-' || n || '-c${i}')::text AS c${i}`);
        else if (t === 'numeric') out.push(`(n::numeric / ${i + 1})::numeric(20,5) AS c${i}`);
        else out.push(`(n % 2 = 0)::bool AS c${i}`);
    }
    return out.join(', ');
}

let sum = 0;
function report(name: string, calls: number, times: number[], before: NodeJS.CpuUsage): void {
    const after = process.cpuUsage();
    times.sort((a, b) => a - b);
    const cpu = (after.user + after.system - before.user - before.system) / 1000 / calls;
    console.log(name + '\t' + times[Math.floor(calls / 2)].toFixed(4) + '\t' + cpu.toFixed(4));
}
function step(name: string, calls: number, f: () => void): void {
    for (let i = 0; i < calls / 4; i++) f();
    const times: number[] = [];
    const before = process.cpuUsage();
    for (let i = 0; i < calls; i++) {
        const t = performance.now();
        f();
        times.push(performance.now() - t);
    }
    report('step: ' + name, calls, times, before);
}

function dataRow(r: number): Buffer {
    const parts: Buffer[] = [Buffer.from([0, 20])];
    for (let i = 0; i < 20; i++) {
        const text = Buffer.from([String(r * (i + 1)), 'row-' + r + '-c' + i, (r / (i + 1)).toFixed(5), r % 2 === 0 ? 't' : 'f'][i % 4]);
        parts.push(Buffer.from([0, 0, 0, text.length]), text);
    }
    return Buffer.concat(parts);
}

// Each step does the work of 1,000 rows of 20 columns: 20,000 cells, or 5,000 of one type.
function steps(calls: number): void {
    const rows: Buffer[] = [];
    for (let r = 1; r <= ROWS; r++) rows.push(dataRow(r));
    const raw = rows.map((b) => decodeDataRow(b));
    const names: string[] = [];
    for (let i = 0; i < 20; i++) names.push('c' + i);
    const ints: string[] = [];
    const decs: string[] = [];
    for (let r = 0; r < ROWS; r++) for (let i = 0; i < 20; i += 4) { ints.push(String(raw[r][i])); decs.push(String(raw[r][i + 2])); }
    const big = ints.map((s) => '9' + s.padStart(17, '0'));

    step('split 1,000 rows (decodeDataRow)', calls, () => { const all = []; for (let r = 0; r < ROWS; r++) all.push(decodeDataRow(rows[r])); sum += all.length; });
    step('20,000 cells to text', calls, () => { for (let r = 0; r < ROWS; r++) { const c = raw[r]; for (let i = 0; i < 20; i++) sum += (c[i] as Buffer).toString('utf8').length; } });
    step('5,000 BigInt(text), short', calls, () => { const all = new Array(5000); for (let i = 0; i < 5000; i++) all[i] = BigInt(ints[i]); sum += all.length; });
    step('5,000 BigInt(text), 18 digits', calls, () => { const all = new Array(5000); for (let i = 0; i < 5000; i++) all[i] = BigInt(big[i]); sum += all.length; });
    step('5,000 new Decimal(text)', calls, () => { const all = new Array(5000); for (let i = 0; i < 5000; i++) all[i] = new Decimal(decs[i]); sum += all.length; });
    step('1,000 arrays of 20', calls, () => { const all = new Array(ROWS); for (let r = 0; r < ROWS; r++) { const a: unknown[] = new Array(20); for (let i = 0; i < 20; i++) a[i] = ints[i]; all[r] = a; } sum += all.length; });
    step('1,000 objects of 20 computed keys', calls, () => { const all = new Array(ROWS); for (let r = 0; r < ROWS; r++) { const o: Record<string, unknown> = {}; for (let i = 0; i < 20; i++) o[names[i]] = ints[i]; all[r] = o; } sum += all.length; });
    step('1,000 objects of 8 computed keys', calls, () => { const all = new Array(ROWS); for (let r = 0; r < ROWS; r++) { const o: Record<string, unknown> = {}; for (let i = 0; i < 8; i++) o[names[i]] = ints[i]; all[r] = o; } sum += all.length; });
    step('1,000 copies of an object of 20 keys, then 20 computed writes', calls, () => {
        const shape: Record<string, unknown> = {};
        for (let i = 0; i < 20; i++) shape[names[i]] = null;
        const all = new Array(ROWS);
        for (let r = 0; r < ROWS; r++) { const o: Record<string, unknown> = { ...shape }; for (let i = 0; i < 20; i++) o[names[i]] = ints[i]; all[r] = o; }
        sum += all.length;
    });
}

async function main(): Promise<void> {
    const kind = process.argv[2];
    const calls = Number(process.argv[3]);
    const rows = Number(process.argv[4] || ROWS);
    if (kind === 'steps') { steps(calls); } else if (kind === 'pg') {
        const p = new pg.Pool({ connectionString: databaseUrl(), max: 1 });
        for (let i = 0; i < calls; i++) if ((await p.query('select ' + PG + ' from generate_series(1,' + rows + ') g')).rows.length !== rows) throw new Error('wrong rows');
        await p.end();
    } else {
        const conn = await connect(databaseUrl());
        const sql = 'SELECT ' + columns(kind) + ' FROM generate_series(1, ' + rows + ') AS n';
        const ask = async (): Promise<void> => {
            const got = await conn.query(sql, undefined);
            if (got.rows.length !== rows || String(got.rows[rows - 1].c0).length === 0) throw new Error('wrong rows');
        };
        for (let i = 0; i < calls / 4; i++) await ask();
        const times: number[] = [];
        const before = process.cpuUsage();
        for (let i = 0; i < calls; i++) { const t = performance.now(); await ask(); times.push(performance.now() - t); }
        report(rows + ' x 20, ' + kind, calls, times, before);
        // The answer itself, compared with Node by the harness.
        const last = (await conn.query(sql, undefined)).rows;
        let hash = 0;
        const text = JSON.stringify(last, (_k, v) => (typeof v === 'bigint' ? v.toString() + 'n' : v));
        for (let i = 0; i < text.length; i++) hash = (hash * 31 + text.charCodeAt(i)) | 0;
        console.log('answer\t' + text.length + '\t' + hash);
        await conn.close();
    }
    if (sum < 0) console.log(sum);
}
main().then(() => process.exit(0), (e) => { console.log('crashed\t' + e.message); process.exit(1); });
