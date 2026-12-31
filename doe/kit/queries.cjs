// queries.cjs: the queries of rows 8 and 9. Invented data, made by the database itself.
const rows = `SELECT i::int4 AS id, 'Name ' || i AS name, 'user' || i || '@example.test' AS email, i % 3 = 0 AS active,
  timestamptz '2026-01-01 00:00:00+00' + i * interval '61 minutes' AS created, (i * 1.25)::numeric(10,2) AS amount,
  CASE WHEN i % 5 = 0 THEN NULL ELSE 'a short note about row ' || i END AS note, (i * 1000003)::int8 AS count
  FROM generate_series(1, $1::int4) AS i`
exports.queries = {
  one: () => ({ text: 'SELECT 1 AS one' }),
  rows1: () => ({ text: rows, values: [1] }),
  rows100: () => ({ text: rows, values: [100] }),
  rows1000: () => ({ text: rows, values: [1000] }),
}
