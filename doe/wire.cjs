// Row 9 of the baseline (kit-baseline-1231/kit/pgwire.cjs) in the form of this harness: only the decoding of recorded answers.
//   wire.cjs 100|1000 0|8 COUNT     8: the same bytes with +08 in place of +00, so that the time zone is read too
const fs = require('node:fs'), path = require('node:path')
const { Parser } = require('pg-protocol/dist/parser')
const Result = require('pg/lib/result')
const [kind, zone, count] = process.argv.slice(2)
const wire = fs.readFileSync(path.join(process.env.WIRE || path.join(__dirname, 'wire'), kind + '.bin'))
if (zone === '8') for (let i = wire.indexOf('+00'); i >= 0; i = wire.indexOf('+00', i + 1)) wire.write('+08', i)
const chunks = []
for (let i = 0; i < wire.length; i += 65536) chunks.push(wire.subarray(i, i + 65536))
const parser = new Parser()
let result
function message(msg) {
  switch (msg.name) {
    case 'rowDescription': result.addFields(msg.fields); break
    case 'dataRow': result.addRow(result.parseRow(msg.fields)); break
    case 'commandComplete': result.addCommandComplete(msg); break
  }
}
function op() { result = new Result(); for (const chunk of chunks) parser.parse(Buffer.from(chunk), message); return result.rows }
const sum = (rows) => { let r = rows.length; for (const x of rows) r += x.id + x.created.getTime() / 1000 + x.email.length + (x.note === null ? 1 : 0); return r }
let out = JSON.stringify(op()).length
for (let i = 0; i < 3; i++) op()
const t0 = process.cpuUsage()
for (let i = 0; i < +count; i++) out = sum(op())
const c = process.cpuUsage(t0)
console.log(out, 'ms=' + ((c.user + c.system) / 1000).toFixed(2))
