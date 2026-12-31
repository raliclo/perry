// server.cjs: GET /MODE/CS/BYTES. MODE: how the program answers; every mode serializes its rows again for each request.
//   page, route, send, express  the header calls of those programs    created  statusCode and an own length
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
// The calls of a Next page from its cache, of a Next route handler, and of the `send` module, in their order.
const vary = 'rsc, next-router-state-tree, next-router-prefetch, next-router-segment-prefetch'
const modes = {
  page(d, res) {
    const s = JSON.stringify(d); res.setHeader('X-Test', '1'); res.getHeader('vary'); res.setHeader('vary', vary); res.setHeader('Vary', vary); res.setHeader('x-cache', 'HIT'); res.setHeader('x-prerender', '1')
    res.appendHeader('x-stale-time', '300'); res.appendHeader('x-prerender', '1'); res.setHeader('X-Powered-By', 'x'); res.getHeader('Cache-Control'); res.setHeader('Cache-Control', 's-maxage=31536000'); res.setHeader('ETag', '"293et372mi34h"')
    res.getHeader('Content-Type'); res.setHeader('Content-Type', 'text/html; charset=utf-8'); res.setHeader('Content-Length', Buffer.byteLength(s)); res.getHeader('Vary'); res.setHeader('Vary', vary); res.writeHead(200); res.end(s)
  },
  route(d, res) {
    const s = Buffer.from(JSON.stringify(d)); res.setHeader('X-Test', '1'); res.getHeader('vary'); res.setHeader('vary', vary); res.getHeader('content-type'); res.setHeader('content-type', type); res.flushHeaders(); res.write(s); res.end()
  },
  send(d, res) {
    const s = Buffer.from(JSON.stringify(d)); res.getHeader('Accept-Ranges'); res.setHeader('Accept-Ranges', 'bytes'); res.getHeader('Cache-Control'); res.setHeader('Cache-Control', 'public, max-age=0'); res.getHeader('ETag'); res.setHeader('ETag', 'W/"e-1a2c46b40c8"')
    res.getHeader('Content-Type'); res.setHeader('Content-Type', 'text/plain; charset=UTF-8'); res.setHeader('Content-Length', s.length); res.write(s); res.end()
  },
  express(d, res) {
    const s = JSON.stringify(d); res.setHeader('X-Powered-By', 'x'); res.getHeader('Content-Type'); res.setHeader('Content-Type', 'application/json; charset=utf-8'); res.getHeader('Content-Type'); res.setHeader('Content-Length', Buffer.byteLength(s)); res.getHeader('ETag'); res.setHeader('ETag', 'W/"e-1a2c46b40c8"'); res.end(s, 'utf8')
  },
  created(d, res) { const s = JSON.stringify(d); res.statusCode = 201; res.setHeader('Content-Type', type); res.setHeader('Content-Length', Buffer.byteLength(s)); res.end(s) },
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
