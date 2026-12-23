// `db.transaction(fn)` commits when `fn` returns and rolls back when it throws.
// Inside another transaction only its own writes are undone.
import Database from "better-sqlite3";

const db = new Database(":memory:");
db.exec("CREATE TABLE t (id INTEGER PRIMARY KEY, a TEXT)");
const insert = db.prepare("INSERT INTO t VALUES (?, ?)");
const ids = () => db.prepare("SELECT id FROM t ORDER BY id").all().map((row: any) => row.id).join();
const attempt = (label: string, call: () => unknown) => {
  try {
    console.log(label, JSON.stringify(call()), ids(), db.inTransaction);
  } catch (error: any) {
    console.log(label, "threw", error.name, error.code, error.message, ids(), db.inTransaction);
  }
};

const insertMany = db.transaction((rows: [number, string][]) => {
  for (const row of rows) insert.run(row);
  return rows.length;
});
attempt("commit", () => insertMany([[1, "one"], [2, "two"]]));
attempt("constraint", () => insertMany([[3, "three"], [1, "again"]]));

const thrown = { not: "an Error" };
const failing = db.transaction((id: number) => {
  insert.run(id, "x");
  throw thrown;
});
try {
  failing(4);
} catch (error) {
  console.log("same value", error === thrown, ids(), db.inTransaction);
}

const outer = db.transaction((swallow: boolean) => {
  insert.run(5, "outer");
  try {
    failing(6);
  } catch (error) {
    if (!swallow) throw error;
  }
  insertMany([[7, "nested"]]);
  return db.inTransaction;
});
attempt("nested, caught", () => outer(true));
db.exec("DELETE FROM t WHERE id > 2");
attempt("nested, not caught", () => {
  try {
    return outer(false);
  } catch {
    return "rolled back";
  }
});

attempt("arguments and this", () => {
  const f = db.transaction(function (this: any, a: number, b: number) {
    return [this.k, a, b, arguments.length];
  });
  return f.call({ k: "receiver" }, 1, 2);
});
attempt("variants", () => {
  const f = db.transaction((id: number) => insert.run(id, "v").changes);
  return [f.deferred(10), f.immediate(11), f.exclusive(12), f.default(13), f.database === db];
});
attempt("ended by the callback", () => db.transaction(() => (db.exec("COMMIT"), 1))());
attempt("no function", () => db.transaction(1 as any));
attempt("async function", () => db.transaction(async () => insert.run(20, "x"))());
attempt("deferred foreign key", () => {
  db.exec("PRAGMA foreign_keys = ON");
  db.exec("CREATE TABLE child (t_id REFERENCES t (id) DEFERRABLE INITIALLY DEFERRED)");
  return db.transaction(() => db.prepare("INSERT INTO child VALUES (?)").run(99))();
});

const erased: any = db;
attempt("untyped", () => erased.transaction((id: number) => insert.run(id, "u").changes)(30));
const { transaction } = db;
attempt("as a value", () => [typeof transaction, typeof transaction.call(db, () => 1)]);
db.close();
