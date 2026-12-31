// Renders a table with React's own server renderer.
const React = require('react')
const { renderToString } = require('react-dom/server')
const h = React.createElement
const Row = ({ row }) => h('tr', { className: row.id % 2 ? 'odd' : 'even', 'data-id': row.id }, h('td', null, row.id), h('td', { title: row.name }, row.name), h('td', { style: { color: 'red', paddingLeft: row.id } }, row.note && h('em', null, row.note)))
const rows = Array.from({ length: 100 }, (_, i) => ({ id: i, name: 'user <' + i + '>', note: i % 3 ? 'note & ' + i : null }))
const Page = () => h('main', { id: 'page' }, h('h1', null, 'Rows'), h('table', null, h('tbody', null, rows.map((row) => h(Row, { key: row.id, row })))))
const count = +process.argv[2]
let out = renderToString(h(Page))
const t0 = process.cpuUsage()
for (let i = 0; i < count; i++) out = renderToString(h(Page))
const c = process.cpuUsage(t0)
let sum = 0; for (let i = 0; i < out.length; i++) sum = (sum * 31 + out.charCodeAt(i)) | 0
console.log(out.length, sum, 'ms=' + ((c.user + c.system) / 1000).toFixed(2))
