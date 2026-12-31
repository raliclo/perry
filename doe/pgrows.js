// Decodes hand-made PostgreSQL answers with the unmodified pg-protocol parser and pg's Result class.
const { Parser } = require('pg-protocol/dist/parser.js')
const Result = require('pg/lib/result.js')
const i16 = (n) => { const b = Buffer.alloc(2); b.writeInt16BE(n); return b }
const i32 = (n) => { const b = Buffer.alloc(4); b.writeInt32BE(n); return b }
const cs = (s) => Buffer.from(s + '\0')
const msg = (c, ...p) => { const b = Buffer.concat(p); return Buffer.concat([Buffer.from(c), i32(b.length + 4), b]) }
const cols = [['id', 23], ['name', 25], ['email', 25], ['active', 16], ['created', 1184], ['amount', 1700], ['note', 25], ['count', 20]]
function wire(rows) {
  const out = [msg('1'), msg('2'), msg('T', i16(cols.length), ...cols.map(([n, t], i) => Buffer.concat([cs(n), i32(16384), i16(i + 1), i32(t), i16(-1), i32(-1), i16(0)])))]
  for (let r = 0; r < rows; r++) {
    const v = [String(r + 1), 'user number ' + r, 'user' + r + '@example.com', r % 2 ? 't' : 'f', '2026-12-31 10:11:12.345+00', (r * 1.25).toFixed(2), r % 7 ? 'a short note, row ' + r : null, String(r * 1000)]
    out.push(msg('D', i16(8), ...v.map((x) => x === null ? i32(-1) : Buffer.concat([i32(Buffer.byteLength(x)), Buffer.from(x)]))))
  }
  out.push(msg('C', cs('SELECT ' + rows)), msg('Z', Buffer.from('I')))
  return Buffer.concat(out)
}
const mode = process.argv[2] || 'all', rows = +(process.argv[3] || 1000), loops = +(process.argv[4] || 100)
const bytes = wire(rows), chunks = []
for (let i = 0; i < bytes.length; i += 65536) chunks.push(bytes.subarray(i, i + 65536))
function query() {
  const parser = new Parser(), res = new Result()
  const cb = (m) => {
    switch (m.name) {
      case 'rowDescription': res.addFields(m.fields); break
      case 'dataRow': if (mode === 'all') res.addRow(res.parseRow(m.fields)); break
      case 'commandComplete': res.addCommandComplete(m); break
    }
  }
  for (const c of chunks) parser.parse(c, cb)
  return res
}
query()
const t0 = process.cpuUsage(); let last
for (let i = 0; i < loops; i++) last = query()
const c = process.cpuUsage(t0)
if (last.rowCount !== rows || (mode === 'all' && last.rows.length !== rows)) throw new Error('wrong')
console.log(JSON.stringify(last.rows.slice(0, 2)), JSON.stringify(last.rows[rows - 1]), last.command, 'ms=' + ((c.user + c.system) / 1000).toFixed(2))
