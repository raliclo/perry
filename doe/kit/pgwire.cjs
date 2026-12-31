// pgwire.cjs: row 9, only the decoding: the parser of pg-protocol and the Result of pg on recorded bytes. No database, no socket.
//   pgwire.cjs 100|1000 N WARM        wire/KIND.bin holds the answer of the query rowsKIND in queries.cjs (record.cjs wrote it)
const fs = require('node:fs')
const path = require('node:path')
const { Parser } = require('pg-protocol/dist/parser')
const Result = require('pg/lib/result')
const { bench } = require('./bench.cjs')

const wire = fs.readFileSync(path.join(process.env.WIRE || path.join(__dirname, 'wire'), process.argv[2] + '.bin'))
// A socket hands over at most 64 KB at a time.
const chunks = []
for (let i = 0; i < wire.length; i += 65536) chunks.push(wire.subarray(i, i + 65536))

const parser = new Parser()
let result
function message(msg) {          // what pg's Client and Query do with each message
  switch (msg.name) {
    case 'rowDescription': result.addFields(msg.fields); break
    case 'dataRow': result.addRow(result.parseRow(msg.fields)); break
    case 'commandComplete': result.addCommandComplete(msg); break
  }
}
bench(() => {
  result = new Result()
  // A fresh copy, as a socket gives: the parser moves half messages inside the buffer it was handed.
  for (const chunk of chunks) parser.parse(Buffer.from(chunk), message)
  return result.rows
}, 1)
