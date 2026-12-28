A loop that encodes a string into a `Uint8Array` with `charCodeAt` keeps the
array's length and elements at hand when the array is only declared a
`Uint8Array` (a view of an `ArrayBuffer`, a module variable assigned later):
each store tests the held length and falls back to the complete guarded store.
`charCodeAt` of a declared string no longer counts as a call that refuses such
a loop (#14973).
