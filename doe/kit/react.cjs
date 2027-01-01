// react.cjs: row 7, renderToPipeableStream alone. The markup of the Next sample's /item page, into a stream that only counts.
const { Writable } = require('node:stream')
const { createElement: h } = require('react')
const { renderToPipeableStream } = require('react-dom/server')
const { bench } = require('./bench.cjs')

const Row = ({ n, id }) => h('li', { className: 'row', id: 'r' + n }, h('a', { href: '/item/' + (n % 97), title: 't' + n }, 'Item ', n), h('span', null, n * id))
const Page = ({ id }) => h('html', { lang: 'en' }, h('body', null, h('main', null, h('h1', null, 'Item ', id), h('ul', null, Array.from({ length: 24 }, (_, n) => h(Row, { key: n, n, id }))))))

bench((i) => new Promise((ok, bad) => {
  let bytes = 0
  const text = []
  const sink = new Writable({
    write(chunk, encoding, done) { bytes += chunk.length; if (process.env.CHECK) text.push(chunk.toString()); done() },
    final(done) { done(); ok(process.env.CHECK ? text.join('') : bytes) },
  })
  const { pipe } = renderToPipeableStream(h(Page, { id: i % 97 }), { onShellReady() { pipe(sink) }, onError: bad })
}), 1)
