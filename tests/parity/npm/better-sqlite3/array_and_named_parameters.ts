// Arrays fill the anonymous parameters in order, one plain object fills the
// named ones, and the number of values must match the statement.
import Database from "better-sqlite3";

const db = new Database(":memory:");
db.exec("CREATE TABLE t (id INTEGER, a, b)");
const attempt = (label: string, call: () => unknown) => {
  try {
    console.log(label, JSON.stringify(call()));
  } catch (error: any) {
    console.log(label, error.name, error.message);
  }
};
const anonymous = db.prepare("INSERT INTO t VALUES (?, ?, ?)");
const named = db.prepare("INSERT INTO t VALUES (@id, $a, :b)");
class Row {
  id = 1;
  a = "x";
  b = "y";
}
const withGetter = {
  id: 9,
  get a() {
    return "gotten";
  },
  b: "y",
};
const list = ["x", "a longer text"];

attempt("array", () => anonymous.run([1, "x", "a longer text"]));
attempt("array then value", () => anonymous.run([2, "x"], "y"));
attempt("value then array", () => anonymous.run(3, list));
attempt("two arrays", () => anonymous.run([4], list));
attempt("spread", () => anonymous.run(5, ...list));
attempt("array in an array", () => anonymous.run([[1], "x", "y"]));
attempt("short array", () => anonymous.run([1, "x"]));
attempt("empty array", () => anonymous.run([]));
attempt("long array", () => anonymous.run([1, 2, 3, 4]));
attempt("array with a hole", () => anonymous.run([6, , "y"]));

attempt("named", () => named.run({ id: 7, a: "x", b: "a longer text" }));
attempt("named with more keys", () => named.run({ id: 8, a: "x", b: "y", c: 1 }));
attempt("named undefined", () => named.run({ id: 8, a: undefined, b: null }));
attempt("named getter", () => named.run(withGetter));
attempt("null prototype", () => named.run(Object.assign(Object.create(null), new Row())));
attempt("missing name", () => named.run({ id: 1, a: "x" }));
attempt("prefixed names", () => named.run({ "@id": 1, $a: "x", ":b": "y" }));
attempt("inherited names", () => named.run(Object.create({ id: 1, a: "x", b: "y" })));
attempt("class instance", () => named.run(new Row()));
attempt("no object", () => named.run());
attempt("values for names", () => named.run(1, "x", "y"));
attempt("two objects", () => named.run({ id: 1, a: 1, b: 1 }, { id: 2 }));
attempt("boolean in an object", () => named.run({ id: 1, a: true, b: "y" }));
attempt("object for ?", () => anonymous.run({ a: 1 }));

const mixed = db.prepare("SELECT ? AS p, @x AS x, ? AS q, @x AS again");
attempt("mixed", () => mixed.get("p", { x: "named" }, "q"));
attempt("mixed, object first", () => mixed.get({ x: "named" }, ["p", "q"]));
attempt("numbered", () => db.prepare("SELECT ?2 AS a, ?1 AS b").get("p", "q"));
attempt("get array", () => db.prepare("SELECT ? AS a, ? AS b").get(list));
attempt("all array", () => db.prepare("SELECT id FROM t WHERE a = ? AND id < ? ORDER BY id").all(["x", 3]));
attempt("all named", () => db.prepare("SELECT id FROM t WHERE a = @a ORDER BY id").all({ a: "x" }));
attempt("no parameters, object", () => db.prepare("SELECT 1 AS one").get({ a: 1 }));

const bound = db.prepare("SELECT ? AS v").bind("abc");
attempt("bound", () => [bound.get(), bound.all(), [...bound.iterate()]]);
attempt("bound, then a value", () => bound.get("x"));
attempt("bound twice", () => bound.bind("x"));
attempt("bound names", () => db.prepare("SELECT @v AS v").bind({ v: "x" }).get());
attempt("bind too few", () => db.prepare("SELECT ?, ?").bind("x"));

const erased: any = db;
attempt("untyped array", () => erased.prepare("SELECT ? AS a, ? AS b").get(list));
attempt("untyped named", () => erased.prepare("SELECT @a AS a").all({ a: "x" }));
attempt("untyped bind", () => erased.prepare("SELECT ? AS a").bind(["x"]).get());
const typed = (statement: Database.Statement) => statement.bind("x").get();
attempt("bind on a parameter", () => typed(db.prepare("SELECT ? AS a")));

console.log(JSON.stringify(db.prepare("SELECT * FROM t").all()));
db.close();
