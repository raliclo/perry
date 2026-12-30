// server.cjs: GET /MODE/CS/BYTES. MODE: how the program answers; every mode serializes its rows again for each request.
//   set   res.setHeader(...); res.end(string)          head  res.writeHead(200, {..., content-length}); res.end(string)
//   json  Response.json(rows), sent as a framework does     resp  new Response(JSON.stringify(rows)), sent the same way
const http = require('node:http')
const { rows } = require('./rows.cjs')
const type = 'application/json'
async function send(r, res) {
  res.statusCode = r.status
  r.headers.forEach((v, n) => { res.appendHeader(n, v) })
  let started = false
  await r.body.pipeTo(new WritableStream({ write(c) { if (!started) { started = true; res.flushHeaders() } res.write(c) }, close() { res.end() } }))
}
const modes = {
  set(d, res) { res.setHeader('Content-Type', type); res.setHeader('Cache-Control', 'no-store'); res.end(JSON.stringify(d)) },
  head(d, res) { const s = JSON.stringify(d); res.writeHead(200, { 'Content-Type': type, 'Cache-Control': 'no-store', 'Content-Length': Buffer.byteLength(s) }); res.end(s) },
  json(d, res) { send(Response.json(d), res) },
  resp(d, res) { send(new Response(JSON.stringify(d), { headers: { 'content-type': type } }), res) },
}
const server = http.createServer((req, res) => {
  const [, mode, cs, bytes] = req.url.split('/')
  modes[mode](rows(cs, +bytes), res)
})
server.listen(+process.env.PORT, '127.0.0.1')
process.on('SIGTERM', () => process.exit(0))
