// The response of a rendered page as Next.js writes it: headers by setHeader and appendHeader, some asked for
// again, then the body in chunks. A stand-in: no code of Next.js is in it.
const http = require('node:http');
const chunks = Array.from({ length: 4 }, (_, i) => `<section id="s${i}">${'<p>text</p>'.repeat(200)}</section>`);
http.createServer((req, res) => {
  res.statusCode = 200;
  res.setHeader('Vary', 'RSC, Next-Router-State-Tree, Next-Router-Prefetch, Accept-Encoding');
  res.setHeader('X-Powered-By', 'Next.js');
  res.setHeader('x-nextjs-cache', 'HIT');
  res.setHeader('x-nextjs-prerender', '1');
  res.appendHeader('Set-Cookie', 'a=1; Path=/');
  res.appendHeader('Set-Cookie', 'b=2; Path=/');
  if (!res.getHeader('Cache-Control')) res.setHeader('Cache-Control', 's-maxage=31536000');
  if (!res.hasHeader('Content-Type')) res.setHeader('Content-Type', 'text/html; charset=utf-8');
  res.setHeader('ETag', '"' + req.url.length + '"');
  if (Object.keys(res.getHeaders()).length !== 8) throw new Error('headers');
  for (const chunk of chunks) res.write(chunk);
  res.end();
}).listen(Number(process.env.PORT), '127.0.0.1');
