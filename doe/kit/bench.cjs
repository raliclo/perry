// bench.cjs: the loop of rows 7 to 9, which have no HTTP server.
//   PROGRAM KIND N WARM     WARM operations, "start", N operations, "stop", one line of JSON
//   CHECK=1                 prints the results of five operations instead (compared with Node's)
//   PAUSE=SECONDS           waits after "start", so that a tool can attach before the counted work
//   HOLD=SECONDS            waits 2 s before the work and SECONDS after it, for the memory readings
// The reader outside takes CPU time and memory at "start" and "stop".
const sleep = (s) => new Promise((ok) => setTimeout(ok, s * 1000))

exports.bench = async function bench(op, together) {
  const n = +process.argv[3], warm = +process.argv[4], hold = +(process.env.HOLD || 0)
  if (process.env.CHECK) {
    for (let i = 0; i < 5; i++) console.log(JSON.stringify(await op(i)))
    process.exit(0)
  }
  const times = new Float64Array(n)
  async function run(count, keep) {
    let next = 0
    async function one() {
      while (next < count) {
        const i = next++, t = performance.now()
        await op(i)
        if (keep) times[i] = performance.now() - t
      }
    }
    const all = []
    for (let k = 0; k < together; k++) all.push(one())
    await Promise.all(all)
  }
  console.log('ready')
  if (hold) await sleep(2)
  await run(warm, false)
  console.log('start')
  if (process.env.PAUSE) await sleep(+process.env.PAUSE)
  const t = performance.now()
  await run(n, true)
  const ms = performance.now() - t
  console.log('stop')
  times.sort()
  console.log(JSON.stringify({ n, ms, p50: times[Math.floor(n * 0.5)], p99: times[Math.floor(n * 0.99)] }))
  if (hold) await sleep(hold)
  process.exit(0)
}
