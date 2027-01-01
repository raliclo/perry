// pg.cjs: row 8, the package pg without HTTP, ten connections. KIND: one | rows1 | rows100 | rows1000. PGHOST and so on name the server.
const pg = require('pg')
const { bench } = require('./bench.cjs')
const { queries } = require('./queries.cjs')
const query = queries[process.argv[2]]
const pool = new pg.Pool({ max: 10 })
bench(async () => (await pool.query(query())).rows, 10)
