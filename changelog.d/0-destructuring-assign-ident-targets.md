An identifier target in a destructuring assignment (`[a, b] = …`, `({ a } = …)`,
and `for ([a] of …)` / `for ({ a } of …)` heads) is now stored like `a = v`. A
`const` target throws `TypeError: Assignment to constant variable.` at that
element, after the earlier elements are assigned, and closes the iterator. An
undeclared target compiles: in sloppy code it creates a global, and in strict
code or a module it throws `ReferenceError` when the store runs. Before, a const
target was overwritten and an undeclared one failed to compile.
