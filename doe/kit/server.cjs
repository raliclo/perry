// server.cjs: rows 1 to 3, one layer more each. MODE=fixed | json | web, PORT.
//   fixed  node:http, a constant answer
//   json   the same body, made from the request: headers read, URL parsed, JSON written
//   web    the same through Request and Response over node:http, the way Next's route handlers use them
// json and web give the answer of the Next sample's /api/echo.
const http = require('node:http')
const mode = process.env.MODE

function fixed(req, res) {
  res.setHeader('Content-Type', 'application/json')
  res.end('{"q":"7","list":[1,2,3]}')
}

function json(req, res) {
  let known = 0
  for (const name in req.headers) if (req.headers[name] !== undefined) known++
  const url = new URL(req.url, 'http://' + req.headers.host)
  if (known === 0 || url.pathname !== '/api/echo') { res.statusCode = 404; res.end(); return }
  res.setHeader('Content-Type', 'application/json')
  res.setHeader('Set-Cookie', 'a=1; Path=/')
  res.end(JSON.stringify({ q: url.searchParams.get('q'), list: [1, 2, 3] }))
}

async function handler(request) {
  const url = new URL(request.url)
  return Response.json({ q: url.searchParams.get('q'), list: [1, 2, 3] }, { headers: { 'set-cookie': 'a=1; Path=/' } })
}
async function web(req, res) {
  const headers = new Headers()
  for (const [name, value] of Object.entries(req.headers)) for (const v of Array.isArray(value) ? value : [value]) headers.append(name, v)
  const stop = new AbortController()
  res.once('close', () => { if (!res.writableFinished) stop.abort() })
  const answer = await handler(new Request('http://' + req.headers.host + req.url, { method: req.method, headers, signal: stop.signal }))
  res.statusCode = answer.status
  answer.headers.forEach((value, name) => { res.appendHeader(name, value) })
  let started = false
  await answer.body.pipeTo(new WritableStream({
    async write(chunk) {
      if (!started) { started = true; res.flushHeaders() }
      if (!res.write(chunk)) await new Promise((ok) => res.once('drain', ok))
    },
    close() { res.end() },
  }))
}

http.createServer({ fixed, json, web }[mode]).listen(+process.env.PORT, '127.0.0.1')
process.on('SIGTERM', () => process.exit(0))
