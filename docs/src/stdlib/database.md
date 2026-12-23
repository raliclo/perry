# Databases

Perry natively implements clients for MySQL, PostgreSQL, SQLite, MongoDB, and Redis.

## MySQL

```typescript
{{#include ../../examples/stdlib/database/snippets.ts:mysql}}
```

## PostgreSQL

```typescript
{{#include ../../examples/stdlib/database/snippets.ts:postgres}}
```

## SQLite

```typescript
{{#include ../../examples/stdlib/database/snippets.ts:sqlite}}
```

The CommonJS export of `better-sqlite3` is its database constructor. Its local
binding does not need to be named `Database`:

```js
const Better = require("better-sqlite3");
const db = new Better(":memory:");
db.close();
```

Statements take their parameters as better-sqlite3 does: single values, arrays,
and one plain object for `@name`, `$name` and `:name`. A Number binds as REAL, a
BigInt as INTEGER, a Buffer or typed array as BLOB, and a BLOB column reads back
as a Buffer. A value SQLite cannot hold, such as a boolean or a Date, throws a
TypeError. A failed statement throws a `SqliteError`:

```js
const insert = db.prepare("INSERT INTO users VALUES (@id, @name)");
const insertAll = db.transaction((users) => {
  for (const user of users) insert.run(user);
});
insertAll([{ id: 1, name: "Ada" }, { id: 2, name: "Lin" }]);
db.pragma("foreign_keys = ON");
```

`iterate()` reads every row when it is called, not one at a time. `expand()`,
`function()`, `aggregate()`, `backup()` and `serialize()` are not available.

### Experimental better-sqlite3 classes

Set `PERRY_BS3_OWNER=1` when running `perry compile` to use the stdlib classes
throughout that program. The default import and CommonJS export share a
constructor. Instances support subclassing, ordinary method overrides and
the named `SqliteError` export. Each call to `prepare` creates a separate
SQLite statement. Reuse that object for repeated queries.

This opt-in path implements `prepare`, `exec` and `close` on databases and
`run`, `get`, `all`, `columns`, `raw` and `safeIntegers` on statements.
The default remains the typed extension. The setting leaves `node:sqlite`
and `bun:sqlite` unchanged.

### better-sqlite3 statement reuse

The legacy stdlib better-sqlite3 provider uses the connection-owned rusqlite statement
cache for SQL validation and `run`, `get`, and `all`. The default capacity is
16 compiled statements per connection. SQL whose Rust whitespace trimming
would remove more than SQLite's ASCII whitespace is prepared uncached with
its original bytes, preserving SQLite validation and Unicode identifiers
(including trailing Unicode inside aliases or comments). Such SQL does not
promise compilation reuse. SQL handles retain their own raw-mode
flag and bind parameters separately on every call. Returning a statement to
the cache clears its bindings. Closing the connection drops its cache.

Reuse is bounded, not a permanent compiled statement per JavaScript handle.
Eviction, schema changes, and overlapping statement leases can require a new
compilation. SQLite recompiles changed schemas when stepping; result column
names and counts are read after that step, including empty query completion.
Metadata-only `columns()` reads use a fresh preparation without executing SQL.
These guarantees describe compilation reuse, not a measured latency speedup.

`run()` accepts statement shapes whose results are not used: a row-returning
statement such as `INSERT ... RETURNING` is stepped to completion, its rows are
discarded, and the reported change count comes from the connection. A step
error makes the call fail instead of reporting a completed run, and `get()` /
`all()` fail rather than returning the rows read before the error.

For a prepared statement, `reader` means the SQL has result columns, even if
a query returns no rows. It is independent of `readonly`: an
`INSERT ... RETURNING` statement has `reader === true` and `readonly === false`.
Reading either property does not execute the statement.

## MongoDB

`mongodb` has no native binding: `import { MongoClient } from "mongodb"`
compiles the real npm `mongodb` driver (and `bson`) from source, so the whole
driver API — cursors, `bulkWrite`, sessions and transactions, change streams —
behaves as it does on Node.

```typescript
{{#include ../../examples/stdlib/database/snippets.ts:mongodb}}
```

## Redis

```typescript
{{#include ../../examples/stdlib/database/snippets.ts:redis}}
```

## Next Steps

- [Cryptography](crypto.md)
- [Overview](overview.md) — All stdlib modules
