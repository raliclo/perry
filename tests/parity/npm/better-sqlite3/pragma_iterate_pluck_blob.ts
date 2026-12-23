// `pragma()`, `iterate()` and `pluck()`, the types a value reads back as, and
// what a Number does in a typed column, in arithmetic and as a rowid.
import Database from "better-sqlite3";

const db = new Database(":memory:");
const attempt = (label: string, call: () => unknown) => {
  try {
    console.log(label, JSON.stringify(call()));
  } catch (error: any) {
    console.log(label, error.name, error.code, error.message);
  }
};
attempt("read", () => db.pragma("user_version"));
attempt("set", () => db.pragma("user_version = 7"));
attempt("simple", () => db.pragma("user_version", { simple: true }));
attempt("not simple", () => db.pragma("user_version", { simple: false }));
attempt("foreign keys", () => [db.pragma("foreign_keys = ON"), db.pragma("foreign_keys", { simple: true })]);
attempt("journal mode", () => db.pragma("journal_mode = WAL"));
attempt("unknown", () => db.pragma("no_such_pragma"));
attempt("unknown, simple", () => typeof db.pragma("no_such_pragma", { simple: true }));
attempt("syntax", () => db.pragma("user_version ="));
attempt("no string", () => db.pragma(1 as any));
attempt("options", () => db.pragma("user_version", 1 as any));
attempt("simple is no boolean", () => db.pragma("user_version", { simple: 1 } as any));
const erased: any = db;
attempt("untyped", () => erased.pragma("user_version", { simple: true }));
attempt("as a value", () => typeof db.pragma);

db.exec("CREATE TABLE t (id INTEGER PRIMARY KEY, i INTEGER, r REAL, s TEXT, n NUMERIC, v)");
const insert = db.prepare("INSERT INTO t VALUES (?, ?, ?, ?, ?, ?)");
insert.run(1, 5, 5, 5, 5, 5);
insert.run(2, 5.5, 5.5, 5.5, 5.5, 5.5);
insert.run(4294967296, 2 ** 53, -0, 1e300, -1, 2 ** 31);
insert.run(4, 5n, 5n, 5n, 5n, 5n);
for (const column of ["id", "i", "r", "s", "n", "v"])
  attempt(column, () => db.prepare(`SELECT typeof(${column}), quote(${column}) FROM t`).raw().all());
attempt("rowid", () => db.prepare("SELECT s FROM t WHERE id = ?").get(4294967296));
attempt("rowid text", () => db.prepare("SELECT count(*) AS n FROM t WHERE id = ?").get("1"));
attempt("in a typed column", () => db.prepare("SELECT id FROM t WHERE i = ? AND v = ?").all(5, 5));
attempt("divide", () => db.prepare("SELECT ? / 2 AS half").get(5));
attempt("limit", () => db.prepare("SELECT id FROM t ORDER BY id LIMIT ? OFFSET ?").all(2, 1));
attempt("fractional rowid", () => insert.run(1.5, 1, 1, 1, 1, 1));

const rows = db.prepare("SELECT id, v FROM t WHERE id < ? ORDER BY id");
attempt("iterate", () => {
  const seen = [];
  for (const row of rows.iterate(10)) seen.push(row);
  return seen;
});
attempt("iterate and stop", () => {
  for (const row of rows.iterate(10)) return row;
});
attempt("iterate by hand", () => {
  const iterator = rows.iterate(2);
  return [iterator.next(), iterator.next(), iterator[Symbol.iterator]() === iterator];
});
attempt("iterate raw", () => [...db.prepare("SELECT 1, 'x'").raw().iterate()]);
attempt("iterate a write", () => db.prepare("DELETE FROM t WHERE id = 99").iterate());
attempt("get a write", () => db.prepare("DELETE FROM t WHERE id = 1").get());
attempt("all a write", () => db.prepare("DELETE FROM t WHERE id = 1").all());

attempt("pluck", () => rows.pluck().all(10));
attempt("pluck get", () => rows.get(2));
attempt("pluck off", () => rows.pluck(false).get(2));
attempt("pluck a write", () => db.prepare("DELETE FROM t").pluck());
attempt("pluck then raw", () => db.prepare("SELECT 1, 2").pluck().raw().get());

const blob = db.prepare("SELECT ? AS v").get(Buffer.from([0, 1, 255])) as any;
console.log(Buffer.isBuffer(blob.v), blob.v.length, blob.v.toString("hex"));
const empty = db.prepare("SELECT zeroblob(0) AS v").pluck().get() as any;
console.log(Buffer.isBuffer(empty), empty.length);
db.close();
