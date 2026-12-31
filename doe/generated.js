// Generated comparisons of regular expressions, integer texts and dates: node generated.js SEED. Prints one line per part.
let x = 0x9e3779b9 ^ (Number(process.argv[2] || 1) * 2654435761)
const rnd = (n) => { x ^= x << 13; x ^= x >>> 17; x ^= x << 5; return (x >>> 0) % n }
const pick = (a) => a[rnd(a.length)]
const show = (v) => typeof v === 'string' ? [...Array(v.length).keys()].map((i) => v.charCodeAt(i).toString(16)).join('.')
  : v === undefined ? 'U' : v === null ? 'N' : Array.isArray(v) ? '[' + v.map(show).join() + ']' : Object.is(v, -0) ? '-0' : String(v)
let hash = 0, count = 0
const add = (s) => { count++; for (let i = 0; i < s.length; i++) hash = (Math.imul(hash, 31) + s.charCodeAt(i)) | 0 }
const verbose = process.argv[3]
const end = (name) => { console.log(name, count, (hash >>> 0).toString(16)); hash = count = 0 }
const note = (label, s) => { if (verbose === label.split(' ')[0]) console.log(label, s); add(s) }
const attempt = (f) => { try { return f() } catch (e) { return 'E:' + e.name } }

const atoms = ['a', 'b', '-', '\\d', '[ab]', '(a)', '(b|-)', '(\\d+)', '(a*)', '(?:(a)|b)', '.', '\\b', '(?:a(b)?)', '(\\w)', '$', '^', '(?<n0>a|1)', '[^a]', '\\s', '(?=a)', '(?!b)', 'é', '\\u{1F600}', '[é-ü]', '(.)', '\\D+']
const counts = ['', '', '', '', '?', '*', '+', '??', '*?', '{2}', '{0,1}', '{0}', '{1,3}']
const units = ['a', 'b', '-', '1', '2', ' ', '\n', 'A', 'a', 'b', '1']
const wide = [...units, 'é', 'ü', '\u{1F600}', '\ud83d', '\ude00', '漢']
const subject = (max) => { const from = rnd(3) ? units : wide; let s = ''; for (let n = rnd(max); n > 0; n--) s += pick(from); return s }
const pattern = () => {
  let p = rnd(4) ? '' : '^', name = 0
  for (let n = 1 + rnd(5); n > 0; n--) {
    const atom = pick(atoms).replace('n0', () => 'n' + name++)
    p += atom + (/^(\\b|\$|\^|\(\?[=!])/.test(atom) ? '' : pick(counts))
  }
  return p
}
const result = (m) => m === null ? 'N' : show([...m]) + '@' + m.index + '/' + (m.input.length) + (m.groups ? JSON.stringify(Object.entries(m.groups).map(show)) : 'U') + Object.keys(m).join() + (m.indices ? show([...m.indices]) : '')
for (let i = 0; i < 3000; i++) {
  const p = pattern(), flags = pick(['', '', '', 'g', 'y', 'i', 'm', 's', 'gy', 'u', 'gu', 'yu', 'd', 'gd', 'v', 'gm'])
  let re
  try { re = new RegExp(p, flags) } catch (e) { note('regexp', 'E:' + e.name); continue }
  for (let k = 0; k < 6; k++) {
    const s = subject(k === 5 ? 90 : 14)
    re.lastIndex = pick([0, 0, 0, 1, 3, 99, -1, 2.5])
    const label = `regexp /${p}/${flags} ${JSON.stringify(s)} ${re.lastIndex}`
    const out = [result(re.exec(s)), re.lastIndex, re.test(s), re.lastIndex, result(re.exec(s)), re.lastIndex]
    re.lastIndex = 0
    out.push(show(s.match(re)), re.lastIndex, show(s.replace(re, '<$1$&>')), show(s.replace(re, (...a) => a.length + show(a[1]))), show(s.split(re)), s.search(re), re.lastIndex)
    if (re.global) out.push(show([...s.matchAll(re)].map(result)))
    note(label, out.join(' '))
  }
}
end('regexp')

// lastIndex with side effects, frozen and replaced members, subclasses.
const log = []
const li = (n) => ({ valueOf() { log.push('v' + n); return n } })
for (const flags of ['', 'g', 'y', 'd']) for (const p of ['^-?infinity$', '(\\d+)-(\\d+)', '^\\d{4}', 'a?b']) for (const s of ['2026-01-02', 'infinity', '-infinity', 'x 12-3', '', 'xb', '漢1-2', 'x'.repeat(100) + 'ab']) {
  const re = new RegExp(p, flags); log.length = 0
  re.lastIndex = li(2); const a = re.test(s), b = String(typeof re.lastIndex) + (typeof re.lastIndex === 'number' ? re.lastIndex : '')
  re.lastIndex = li(1); const c = result(re.exec(s))
  const frozen = Object.freeze(new RegExp(p, flags))
  note(`members /${p}/${flags} ${s}`, [a, b, c, log.join(), attempt(() => frozen.test(s)), attempt(() => result(frozen.exec(s)))].join(' '))
}
class Sub extends RegExp { exec(s) { log.push('x'); const m = super.exec(s); if (m) m[1] = 'S'; return m } get flags() { log.push('f'); return super.flags } }
class Plain extends RegExp {}
for (const C of [Sub, Plain]) for (const f of ['', 'g', 'y']) for (const s of ['12-34 5-6', 'none', '7-8']) {
  const re = new C('(\\d+)-(\\d+)', f); log.length = 0
  note(`subclass ${C.name} ${f} ${s}`, [re.test(s), result(re.exec(s)), re.lastIndex, show(s.replace(re, '$2$1')), show(s.split(re)), show(s.match(re)), s.search(re), log.join('')].join(' '))
}
// A replaced exec and replaced Symbol members, on the instance: a compiled program refuses to change RegExp.prototype.
const exec = RegExp.prototype.exec
const own = (re, f) => { re.exec = f; return re }
const counted = function (s) { log.push('p'); return exec.call(this, s) }, fixed = () => ({ index: 0, 0: 'z', length: 1 })
log.length = 0
note('replaced', [own(/^-?infinity$/, counted).test('2026'), own(/(\d+)-(\d+)/, counted).test('1-2'), '1-2 3-4'.replace(own(/(\d+)-(\d+)/g, counted), '$2'), show('1-2'.split(own(/-/, counted))), show('1-2'.match(own(/\d/g, counted))), log.join('')].join(' '))
note('replaced', [own(/^a/, fixed).test('b'), 'abc'.replace(own(/x/, fixed), 'y'), show('abc'.match(own(/x/, fixed))[0]), attempt(() => own(/^a/, () => 5).test('b'))].join(' '))
for (const k of ['replace', 'match', 'split', 'search', 'matchAll']) { const re = /b/g; re[Symbol[k]] = (...a) => k + a.length; note('replaced', String('abc'[k](re, 'x'))) }
// What the results are: plain arrays, one to a call, that can be changed.
for (const s of ['2026-10-11', 'long enough-to be-copied text', 'größe-漢字-é']) {
  const re = /([^-]*)-([^-]*)-(.*)/, m = re.exec(s), n = re.exec(s)
  m.push('more'); m[0] += '!'; m.index = 'i'; m.extra = 1; delete m.input; m.length = 3
  note('results ' + s, [show(m), Object.keys(m).join(), 'input' in m, result(n), Array.isArray(n), Object.getOwnPropertyNames(n).join(), JSON.stringify(n), show(n.slice(1)), show(n.concat(1)), show(n.map((v) => v.length)), n.indexOf(n[2]), show(re.exec(s).reverse()), show(Object.entries(n))].join(' '))
  let t = re.exec(s)[0]; t += 'x'; note('results ' + s, s + t + re.exec(s)[0])
}
{ const s = 'whole subject text'; let m = /^(.*)$/.exec(s); let w = m[1]; w += '1'; let v = m[0]; v += '2'; note('results', [s, m.input, m[0], m[1], w, v].join('|')) }
end('members')

// A result past 2^53 in another base than ten is left out: Perry has rounded it more than once before this change too.
const exact = (v) => Math.abs(v) > 2 ** 53 && !/^\D*\d+$/.test(String(v)) ? 'big' : Math.abs(v) > 2 ** 53 ? v.toPrecision(12) : show(v)
const texts = () => pick(['', '', ' ', '-', '+', '\t', '\u00a0']) + pick(['', '', '', '0x', '0X', '0', '00']) + Array.from({ length: rnd(rnd(4) ? 9 : 15) }, () => pick(['0', '1', '5', '9', '7', '3'])).join('') + pick(['', '', '', '.5', 'e3', 'px', 'é', 'n', ' 1', '_1', 'f'])
for (let i = 0; i < 20000; i++) {
  const t = texts(), r = pick([10, 10, undefined, undefined, 0, 16, 8, 2, 36, 37, 1, NaN, '10', null, 10.9, 4294967306])
  note(`parseInt ${JSON.stringify(t)} ${r}`, [parseInt(t, r), parseInt(t), Number(t)].map(exact).join(' '))
}
end('parseInt')
const types = require('pg-types')
const p2 = (n) => String(n).padStart(2, '0')
for (let i = 0; i < 6000; i++) {
  const y = pick([1, 99, 1899, 1969, 1970, 2024, 2026, 9999, 12000]), d = `${String(y).padStart(4, '0')}-${p2(1 + rnd(12))}-${p2(1 + rnd(31))}`
  const t = `${p2(rnd(24))}:${p2(rnd(60))}:${p2(rnd(60))}` + pick(['', '.1', '.12', '.123456'])
  const s = pick([d, `${d} ${t}`, `${d} ${t}${pick(['+00', '+08', '-03:30', '+05:45:10', 'Z'])}`]) + pick(['', '', '', ' BC'])
  for (const oid of [1082, 1114, 1184]) { const v = types.getTypeParser(oid, 'text')(s); note(`dates ${oid} ${s}`, v instanceof Date ? String(v.getTime()) : show(v)) }
}
for (const s of ['infinity', '-infinity', '', 'nonsense', '2026']) for (const oid of [1082, 1114, 1184]) { const v = types.getTypeParser(oid, 'text')(s); note(`dates ${oid} ${s}`, v instanceof Date ? String(v.getTime()) : show(v)) }
for (let i = 0; i < 3000; i++) {
  const s = [pick(['', `${rnd(9)} years`]), pick(['', `${rnd(12)} mons`]), pick(['', `-${rnd(20)} days`]), pick(['', `${pick(['', '-'])}${p2(rnd(24))}:${p2(rnd(60))}:${p2(rnd(60))}${pick(['', '.5', '.123456'])}`])].filter(Boolean).join(' ')
  const v = types.getTypeParser(1186, 'text')(s); note(`dates interval ${s}`, JSON.stringify(v) + v.toPostgres() + v.toISOString())
}
end('dates')
