// Text parsers of pg-types and calls of regular expressions, one at a time. rx.js NAME COUNT; each pass is N operations.
const types = require('pg-types'), N = 1000
const by = (oid) => types.getTypeParser(oid, 'text')
const list = (f) => Array.from({ length: 64 }, (_, i) => f(i))
const two = (n) => String(n).padStart(2, '0')
const day = list((i) => `20${two(i % 60)}-${two(1 + i % 12)}-${two(1 + i % 28)}`)
const time = list((i) => `${two(i % 24)}:${two(i % 60)}:${two(i * 7 % 60)}`)
const parse = (oid, values, take = Number) => { const f = by(oid); return () => { let r = 0; for (let i = 0; i < N; i++) r += take(f(values[i & 63])); return r } }
const run = (values, f) => () => { let r = 0; for (let i = 0; i < N; i++) r += f(values[i & 63]); return r }
const iv = (x) => (x.years || 0) + (x.days || 0) + (x.minutes || 0) + (x.milliseconds || 0)
const mail = list((i) => `write to user${i}@example${i}.test today`)
const pairs = list((i) => `a=${i}; bb=${i * 3}; ccc=${i * 7}`)
const words = list((i) => `item-${i} and some words behind it`)
const wide = list((i) => `größe ${i} 漢字 ${i * 2}`)
const long = list((i) => 'x'.repeat(400) + i)
const many = new RegExp('^' + '(\\d)'.repeat(20) + '$'), digits = list((i) => String(i % 10).repeat(20))
class Mine extends RegExp {}
const mine = new Mine('(\\d+)-(\\d+)')
const loads = {
  timestamptz0: parse(1184, day.map((d, i) => `${d} ${time[i]}+00`)),
  timestamptz8: parse(1184, day.map((d, i) => `${d} ${time[i]}.${100 + i}+08`)),
  timestamp: parse(1114, day.map((d, i) => `${d} ${time[i]}.${100 + i}`)),
  date: parse(1082, day),
  interval: parse(1186, list((i) => `${1 + i % 3} years ${1 + i % 9} mons ${i % 28} days ${time[i]}.5`), iv),
  int4: parse(23, list((i) => String(i * 1001))),
  float8: parse(701, list((i) => String(i * 1.25))),
  int4Array: parse(1007, list((i) => `{${i},${i * 2},NULL,${i * 1000}}`), (a) => a.length + a[0]),
  textArray: parse(1009, list((i) => `{a${i},"b, ${i}",c}`), (a) => a.length + a[1].length),
  execStart: run(day, (s) => { const m = /(\d+)-(\d+)-(\d+)/.exec(s); return m[1].length + m[3].length + m.index }),
  execLate: run(mail, (s) => { const m = /(\w+)@(\w+)\.test/.exec(s); return m[1].length + m.index }),
  execTried: run(words, (s) => { const m = /(\w+) (some) (\w+)/.exec(s); return m[3].length + m.index }),
  execNull: run(words, (s) => /(\d+)-(\d+)-(\d+)/.exec(s) === null ? 1 : 0),
  execPlain: run(words, (s) => /some \w+/.exec(s)[0].length),
  execWide: run(wide, (s) => { const m = /(\d+) (\S+) (\d+)/.exec(s); return m[2].length + m.index }),
  execNamed: run(day, (s) => { const g = /(?<y>\d+)-(?<m>\d+)-(?<d>\d+)/.exec(s).groups; return g.y.length + g.d.length }),
  execMany: run(digits, (s) => many.exec(s)[20].length),
  execSubclass: run(day, (s) => mine.exec(s)[2].length),
  globalExec: run(pairs, (s) => { const re = /(\w+)=(\d+)/g; let m, r = 0; while ((m = re.exec(s)) !== null) r += m[2].length + m.index; return r }),
  matchAll: run(pairs, (s) => { let r = 0; for (const m of s.matchAll(/(\w+)=(\d+)/g)) r += m[1].length; return r }),
  replaceGroups: run(pairs, (s) => s.replace(/(\w+)=(\d+)/g, '$2=$1').length),
  replaceFn: run(pairs, (s) => s.replace(/(\w+)=(\d+)/g, (_, a, b) => b + a).length),
  splitRe: run(pairs, (s) => s.split(/; */).length),
  testMiss: run(words, (s) => /^-?infinity$/.test(s) ? 1 : 0),
  testHit: run(day, (s) => /^\d{4}-\d\d-\d\d$/.test(s) ? 1 : 0),
  testOptional: run(day, (s) => /^-?\d+/.test(s) ? 1 : 0),
  testFree: run(words, (s) => /some/.test(s) ? 1 : 0),
  testClass: run(words, (s) => /[xyz]/.test(s) ? 1 : 0),
  testLong: run(long, (s) => /^a?b/.test(s) ? 1 : 0),
  parseIntDigits: run(list((i) => String(i * 977)), (s) => parseInt(s, 10) + parseInt(s)),
  parseIntOther: run(list((i) => ` -${i}px`), (s) => parseInt(s, 10)),
  parseIntHex: run(list((i) => (i * 977).toString(16)), (s) => parseInt(s, 16)),
}
module.exports = loads
const [name, count] = process.argv.slice(2)
if (name === 'list') console.log(Object.keys(loads).join(' '))
else {
  const f = loads[name]
  let out = f(); f(); f()
  const t0 = process.cpuUsage()
  for (let i = 0; i < +count; i++) out = f()
  const c = process.cpuUsage(t0)
  console.log(out, 'ms=' + ((c.user + c.system) / 1000).toFixed(2))
}
