// One static file per request. MODE=pipe: fs.createReadStream(file).pipe(res). MODE=send: the npm package "send" (npm i send).
// PORT, MODE and FILE come from the environment; the file is made when it is absent (19,516 bytes of CSS rules).
const http = require('node:http'), fs = require('node:fs'), path = require('node:path');
const F = path.resolve(process.env.FILE || 'static.css'), mode = process.env.MODE || 'pipe';
if (!fs.existsSync(F)) {
  let css = '';
  for (let i = 0; css.length < 19516; i++) css += `.rule-${i} { margin: ${i % 40}px; color: #${(i * 2654435 % 0xffffff).toString(16).padStart(6, '0')}; }\n`;
  fs.writeFileSync(F, css.slice(0, 19516));
}
const size = fs.statSync(F).size;
const modes = {
  pipe: (req, res) => {
    res.setHeader('Content-Type', 'text/css; charset=UTF-8'); res.setHeader('Content-Length', size);
    fs.createReadStream(F).pipe(res);
  },
  send: (req, res) => { require('send')(req, '/' + path.basename(F), { root: path.dirname(F), maxAge: 31536000 }).pipe(res); },
};
http.createServer(modes[mode]).listen(+process.env.PORT || 0, '127.0.0.1', function () { console.log('up', this.address().port); });
process.on('SIGTERM', () => process.exit(0));
