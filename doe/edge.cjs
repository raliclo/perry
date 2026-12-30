// edge.cjs CASE: what the switches must not change. Each case is one handler (and some requests) on a server of its own;
// the raw answers are printed, only the value of Date is masked. stdout must equal Node's. / 印出原始回應，僅遮蔽 Date 的值
const http = require('node:http'), net = require('node:net')
const lone = JSON.parse('"a\\ud800b"'), say = (...x) => console.log(...x)
const get = (path = '/', more = '', version = '1.1', method = 'GET') => `${method} ${path} HTTP/${version}\r\nHost: x\r\n${more}\r\n`
const attempt = f => { try { return f() } catch (e) { return `${e.name} ${e.code}` } }
const zh = '中正路', big = { list: Array.from({ length: 900 }, (_, i) => ({ i, name: zh + i, tail: 'x'.repeat(i % 9) })) }
const state = res => say('state', res.headersSent, res.writableEnded, res.finished, res.statusCode, res.statusMessage, typeof res._header)
const all = res => say(JSON.stringify(res.getHeaders()), res.getHeaderNames().join(), (res.getRawHeaderNames?.() ?? []).join())
// name: [handler, requests, one after the other on one connection, server options]
const cases = {
  json: [(q, r) => { r.setHeader('Content-Type', 'application/json'); r.end(JSON.stringify({ a: 1, zh })) }],
  many: [(q, r) => { for (let i = 0; i < 40; i++) r.setHeader('X-H' + i, 'v' + i); r.end('body') }],
  numbers: [(q, r) => { r.setHeader('X-N', 12); r.setHeader('X-Z', 0); r.setHeader('X-F', 1.5); r.setHeader('X-M', -3); r.setHeader('X-B', 9007199254740993); r.end('n') }],
  duplicate: [(q, r) => { r.setHeader('X-A', '1'); r.setHeader('X-B', 'b'); r.setHeader('x-a', '2'); r.end('dup') }],
  emptyvalue: [(q, r) => { r.setHeader('X-E', ''); r.setHeader('X-T', 'a\tb '); r.end('e') }],
  arrays: [(q, r) => { r.setHeader('Set-Cookie', ['a=1', 'b=2']); r.setHeader('X-L', ['p', 'q']); r.end('arr') }],
  latin: [(q, r) => { r.setHeader('X-L', 'caf\u00e9'); r.end('latin') }],
  invalid: [(q, r) => { say(attempt(() => r.setHeader('bad name', 'x')), attempt(() => r.setHeader('X-V', 'a\nb')), attempt(() => r.setHeader('X-U', undefined)), attempt(() => r.setHeader('', 'x')), attempt(() => r.setHeader('X-C', zh))); r.setHeader('X-Ok', '1'); r.end('i') }],
  getters: [(q, r) => { r.setHeader('X-A', 'a'); say(r.getHeader('x-a'), r.hasHeader('X-A'), r.getHeader('none')); r.setHeader('X-B', 5); all(r); r.end('g') }],
  after: [(q, r) => { r.setHeader('X-A', 'a'); r.setHeader('X-N', 7); state(r); r.end('after'); state(r); all(r); say(typeof r.getHeader('x-n'), attempt(() => r.setHeader('X-C', '1')), attempt(() => r.removeHeader('X-A')), attempt(() => r.writeHead(200))) }],
  headtext: [(q, r) => { r.setHeader('X-A', 'a'); r.end('t'); say(r._header.replace(/Date: .*/, 'Date: *')) }],
  remove: [(q, r) => { r.setHeader('X-A', 'a'); r.setHeader('X-B', 'b'); r.removeHeader('x-a'); r.setHeader('X-C', 'c'); r.end('r') }],
  removedate: [(q, r) => { r.setHeader('X-A', 'a'); r.removeHeader('Date'); r.end('r') }],
  removelength: [(q, r) => { r.setHeader('X-A', 'a'); r.removeHeader('Content-Length'); r.end('r') }],
  removeconnection: [(q, r) => { r.setHeader('X-A', 'a'); r.removeHeader('Connection'); r.end('r') }],
  merge: [(q, r) => { r.setHeader('X-A', 'a'); r.setHeader('X-B', 'b'); r.writeHead(201, { 'x-a': 'new', 'X-C': 'c' }); r.end('m') }],
  mergelength: [(q, r) => { r.setHeader('X-A', 'a'); r.writeHead(200, { 'Content-Length': 2 }); r.end('ok') }],
  statuscode: [(q, r) => { r.statusCode = +q.url.slice(1); r.setHeader('X-A', 'a'); r.end('body') }, ['/201', '/404', '/500', '/299', '/999', '/204', '/304'].map(p => get(p))],
  message: [(q, r) => { r.statusCode = 200; r.statusMessage = 'Fine'; r.setHeader('X-A', 'a'); r.end('m') }],
  owndate: [(q, r) => { r.setHeader('Date', 'then'); r.setHeader('X-A', 'a'); r.end('d') }],
  nodate: [(q, r) => { r.sendDate = false; r.setHeader('X-A', 'a'); r.end('d') }],
  ownlength: [(q, r) => { r.setHeader('Content-Length', q.url === '/s' ? '4' : 4); r.setHeader('X-A', 'a'); r.end('four') }, [get('/s'), get('/n')]],
  longlength: [(q, r) => { r.setHeader('Content-Length', 3); r.end('four') }],
  strict: [(q, r) => { r.strictContentLength = true; r.setHeader('Content-Length', 3); say(attempt(() => { r.end('four'); return 'sent' })); q.socket.destroy() }],
  ownconnection: [(q, r) => { r.setHeader('Connection', 'close'); r.end('c') }],
  ownkeepalive: [(q, r) => { r.setHeader('Keep-Alive', 'timeout=9'); r.end('c') }],
  encoding: [(q, r) => { r.setHeader('Transfer-Encoding', 'chunked'); r.end('te') }],
  trailer: [(q, r) => { r.setHeader('Trailer', 'X-T'); r.addTrailers({ 'X-T': 'v' }); r.end('tr') }],
  head: [(q, r) => { r.setHeader('X-A', 'a'); r.end('hidden') }, [get('/', '', '1.1', 'HEAD'), get()]],
  old: [(q, r) => { r.setHeader('X-A', 'a'); r.end('old') }, [get('/', '', '1.0')]],
  oldkeep: [(q, r) => { r.setHeader('X-A', 'a'); r.end('old') }, [get('/', 'Connection: keep-alive\r\n', '1.0')]],
  close: [(q, r) => { r.setHeader('X-A', 'a'); r.end('bye') }, [get('/', 'Connection: close\r\n')]],
  empty: [(q, r) => { r.setHeader('X-A', 'a'); q.url === '/u' ? r.end() : r.end('') }, [get('/u'), get('/e')]],
  bytes: [(q, r) => { r.setHeader('X-A', 'a'); r.end(q.url === '/u' ? new Uint8Array([65, 66]) : Buffer.from(zh)) }, [get('/u'), get('/b')]],
  encodings: [(q, r) => { r.setHeader('X-A', 'a'); r.end('caf\u00e9', q.url.slice(1)) }, ['/latin1', '/utf8', '/utf16le', '/hex'].map(p => get(p))],
  callback: [(q, r) => { r.on('finish', () => say('finish')); r.setHeader('X-A', 'a'); r.end('cb', () => say('callback')) }],
  callbacks2: [(q, r) => { r.setHeader('X-A', 'a'); r.end(() => say('callback')) }],
  badchunk: [(q, r) => { r.setHeader('X-A', 'a'); say(attempt(() => r.end(5)), attempt(() => r.end({}))); r.end('ok') }],
  write: [(q, r) => { r.setHeader('X-A', 'a'); r.write('one'); r.end('two') }],
  flush: [(q, r) => { r.setHeader('X-A', 'a'); r.flushHeaders(); r.end('two') }],
  twice: [(q, r) => { r.on('error', e => say(e.code)); r.setHeader('X-A', 'a'); r.end('one'); r.end('two'); r.end(); state(r) }],
  replaced: [(q, r) => { const old = r.writeHead; r.writeHead = function (...a) { say('writeHead', a.length, a[0]); this.setHeader('X-Late', 'l'); return old.apply(this, a) }; r.setHeader('X-A', 'a'); r.end('rep') }],
  prototype: [(q, r) => { r.setHeader('X-A', 'a'); r.end('proto') }, undefined, {}, () => { const old = http.ServerResponse.prototype.writeHead; http.ServerResponse.prototype.writeHead = function (...a) { say('patched', a[0]); return old.apply(this, a) } }],
  setheaderproto: [(q, r) => { r.setHeader('X-A', 'a'); r.end('proto') }, undefined, {}, () => { const old = http.ServerResponse.prototype.setHeader; http.ServerResponse.prototype.setHeader = function (n, v) { return old.call(this, n + '-P', v) } }],
  chain: [(q, r) => { say(r.setHeader('X-A', 'a') === r, r.setHeader('X-B', 'b').setHeader('X-C', 'c').end('ch') === r) }],
  setheaders: [(q, r) => { r.setHeader('X-A', 'a'); r.setHeaders(new Map([['X-M', 'm']])); r.appendHeader('X-A', 'more'); r.end('s') }],
  later: [(q, r) => { r.setHeader('X-A', 'a'); setImmediate(() => { r.setHeader('X-B', 'b'); r.end('later') }) }],
  pipelined: [(q, r) => { r.setHeader('X-U', q.url.slice(1)); setTimeout(() => r.end('p' + q.url), q.url === '/1' ? 20 : 0) }, [get('/1') + get('/2') + get('/3')]],
  requests: [(q, r) => { r.setHeader('X-A', 'a'); r.end('m') }, [get(), get(), get()], { maxRequestsPerSocket: 2 }],
  timeout0: [(q, r) => { r.setHeader('X-A', 'a'); r.end('m') }, undefined, { keepAliveTimeout: 0 }],
  post: [(q, r) => { let n = 0; q.on('data', d => { n += d.length }); q.on('end', () => { r.setHeader('X-A', 'a'); r.end('got ' + n) }) }, ['POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\n\r\nhello', get()]],
  big: [(q, r) => { r.setHeader('X-A', 'a'); const s = JSON.stringify(big); say(s.length, s.charCodeAt(30), s.at(-1)); r.end(s) }],
  huge: [(q, r) => { r.setHeader('X-A', 'a'); const s = JSON.stringify(Array(200).fill(big)); say(s.length, s.slice(100, 120)); r.end(s) }],
  collected: [(q, r) => { r.setHeader('X-A', 'a' + q.url); let k = []; for (let i = 0; i < 60000; i++) k.push({ i, s: 'x' + i }); r.setHeader('X-B', 'b' + k.length); k = Array.from({ length: 50000 }, (_, i) => [i]); r.end('c' + k.length) }, Array.from({ length: 6 }, (_, i) => get('/' + i))],
  loneend: [(q, r) => { r.setHeader('X-A', 'a'); r.end(lone) }],
  lonejson: [(q, r) => { const s = JSON.stringify({ lone, zh }); say(s, s.length); r.setHeader('X-A', 'a'); r.end(s) }],
  response: [async (q, r) => { const x = q.url === '/l' ? Response.json({ lone }) : q.url === '/j' ? Response.json(big, { status: 201, headers: { 'x-a': 'b' } }) : new Response(q.url === '/n' ? lone : JSON.stringify(big)); say(x.status, x.headers.get('content-type')); const t = await x.text(); say(t.length, t.slice(0, 40)); r.setHeader('X-A', 'a'); r.end(t.slice(0, 50)) }, ['/l', '/j', '/s', '/n'].map(p => get(p))],
  text: [(q, r) => { const h = new Headers({ 'x-zh': 'caf\u00e9' }), u = new Request('http://a/' + zh + '?q=' + zh, { method: 'POST', body: zh }); say(h.get('x-zh'), u.url, attempt(() => new Headers({ 'x': zh }))); u.text().then(t => { say(t); r.setHeader('X-A', 'a'); r.end(t) }) }],
  scan: [(q, r) => { for (const v of [[''], ['a'.repeat(600000)], [zh.repeat(200000)], ['\u007f\u0080\u07ff\u0800\uffff'], ['\u{1f600}'.repeat(5)], { [zh]: [lone, '\udc00'] }]) { const s = JSON.stringify(v), i = JSON.stringify(v, null, 1); say(s.length, i.length, s.charCodeAt(s.length - 3), s.indexOf(']'), JSON.parse(s)[0]?.length, encodeURIComponent(s.slice(0, 4)), s === JSON.stringify(JSON.parse(s))) } r.end('s') }],
}
const [name] = process.argv.slice(2)
if (name === 'list') { say(Object.keys(cases).join(' ')); process.exit(0) }
const [handler, requests = [get(), get()], options = {}, before] = cases[name]
before?.()
const server = http.createServer(options, handler)
if (options.maxRequestsPerSocket) server.maxRequestsPerSocket = options.maxRequestsPerSocket
server.on('clientError', (e, s) => { say('clientError', e.code); s.destroy() })
server.listen(0, '127.0.0.1', async () => {
  const port = server.address().port
  let c, closed = true
  for (const text of requests) {
    let got = Buffer.alloc(0), wake
    if (closed) { c = net.connect(port, '127.0.0.1'); closed = false; const mine = c; mine.on('close', () => { if (c === mine) closed = true; wake?.() }); mine.on('error', () => {}) }
    const data = d => { got = Buffer.concat([got, d]); clearTimeout(timer); timer = setTimeout(wake, 150) }
    let timer
    c.on('data', data); c.write(text)
    await new Promise(done => { wake = done; timer = setTimeout(done, 3000) })
    clearTimeout(timer); c.off('data', data)
    const cut = got.indexOf('\r\n\r\n') + 4, body = got.subarray(cut)
    say(JSON.stringify(got.subarray(0, cut).toString('latin1').replace(/Date: [A-Z].*?GMT/g, 'Date: *')), body.length < 400 ? JSON.stringify(body.toString('latin1').replace(/Date: [A-Z].*?GMT/g, 'Date: *')) : `${body.length} ${require('node:crypto').createHash('sha256').update(body).digest('hex')}`, closed ? 'closed' : 'open')
  }
  process.exit(0)
})
