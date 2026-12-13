On `--target web`, an array binding pattern of `const` identifiers, holes and a rest
identifier (`const [x, , z] = arr`, `const [head, ...tail] = arr`) over a plain array
is one runtime bridge call instead of one per element step plus the entry check and the
close; `const [x, , z] = arr` in a loop runs about 5.6x faster in Chrome. Other sources
(strings, `Set`, `Map`, generators, a patched array iterator) still run the iterator
protocol. An object pattern (`const { a, b } = o`) checks its source for `null` and
`undefined` without a bridge call.
