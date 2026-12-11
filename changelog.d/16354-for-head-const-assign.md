A `for (x of …)`, `for (x in …)` or `for await (x of …)` whose head is an
existing `const` binding (or a class's inner name binding) now throws
`TypeError: Assignment to constant variable.` when the first value arrives,
before the body runs, and closes the iterator; it previously assigned the
constant and ran the body. A `for await` or generator `for … of` with a bare
identifier, member or destructuring-assignment head now assigns the existing
target instead of binding a fresh local.
