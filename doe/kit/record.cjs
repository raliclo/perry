// record.cjs OUT_DIR: writes the bytes that the server sends for rows100 and rows1000. PGHOST and so on name the server.
const fs = require('node:fs')
const path = require('node:path')
const pg = require('pg')
const { queries } = require('./queries.cjs')
async function main() {
  const client = new pg.Client()
  await client.connect()
  await client.query("SET TIME ZONE 'UTC'")
  for (const kind of ['100', '1000']) {
    const parts = []
    const keep = (chunk) => parts.push(Buffer.from(chunk))
    client.connection.stream.on('data', keep)
    await client.query(queries['rows' + kind]())
    client.connection.stream.off('data', keep)
    fs.writeFileSync(path.join(process.argv[2], kind + '.bin'), Buffer.concat(parts))
  }
  await client.end()
}
main()
