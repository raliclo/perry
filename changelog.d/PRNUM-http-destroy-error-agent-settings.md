fix(http): the error given to `ClientRequest.destroy(error)` reaches the
request's `'error'` listeners, also while a response is streaming and before
`end()`; it was replaced by `socket hang up`, or dropped. `http.Agent`'s
`maxSockets`, `maxFreeSockets`, `maxTotalSockets`, `keepAliveMsecs` and
`totalSocketCount` read back whatever was assigned instead of `NaN`, the error
for a wrong `options.agent` says what was received, and `"name" in handle` is
true for an own property that holds `undefined`. Refs #17838.
