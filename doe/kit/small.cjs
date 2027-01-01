// small.cjs: a small service as a site runs many of them: a table of 200 entries, an interval timer, JSON answers of about 1.5 kB. PORT.
const http = require('node:http')
const table = new Map()
for (let i = 0; i < 200; i++) table.set('item-' + i, { id: i, name: 'entry ' + i, count: 0, at: new Date(1798732800000 + i).toISOString() })
let tick = 0
setInterval(() => {
  tick++
  for (let i = 0; i < 10; i++) {
    const old = table.get('item-' + ((tick * 10 + i) % 200))
    table.set('item-' + old.id, { ...old, count: old.count + 1, seen: new Date(1798732800000 + tick * 1000).toISOString() })
  }
}, 1000)
http.createServer((req, res) => {
  const url = new URL(req.url, 'http://' + req.headers.host)
  const from = +(url.searchParams.get('q') || 0) % 180
  const list = []
  for (let i = from; i < from + 15; i++) { const e = table.get('item-' + i); list.push({ id: e.id, name: e.name, at: e.at, even: e.id % 2 === 0 }) }
  res.setHeader('Content-Type', 'application/json')
  res.end(JSON.stringify({ path: url.pathname, known: Object.keys(req.headers).length > 0, list }))
}).listen(+process.env.PORT, '127.0.0.1')
process.on('SIGTERM', () => process.exit(0))
