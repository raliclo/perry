// plain.cjs KIND N: a program without JSON and without a server; no switch may change it. / 不使用 JSON、也沒有伺服器的程式
const [kind, count] = process.argv.slice(2), n = +count
const text = ['alpha road', '中正路北段', 'blue bridge', '河岸國小'], kinds = {
  text() { let h = 0; for (let i = 0; i < n; i++) { const s = text[i & 3] + '-' + i; h = (h + s.length + s.toUpperCase().charCodeAt(2) + s.split('-').length) | 0 } return h },
  map() { const m = new Map(); let h = 0; for (let i = 0; i < n; i++) { m.set('k' + (i % 500), { i }); h = (h + m.get('k' + ((i * 7) % 500) )?.i) | 0 } return h },
  bytes() { let h = 0; for (let i = 0; i < n; i++) { const b = Buffer.from(text[i & 3]); h = (h + b.length + b.toString('utf8').length) | 0 } return h },
}
console.log(kind, kinds[kind]())
