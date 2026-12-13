`--target web`: `new Promise(executor)` outside an async body builds the host's
promise and runs its executor. It used to build a plain object without calling
the executor, so `.then` callbacks never ran and `await` of it yielded the
object (#16602).

`--target web`: `new Promise(executor)` inside an async body no longer throws
`Promise resolver [object Object] is not a function`; a closure passed to a
built-in constructor there reaches it as a callable function (#16603).
