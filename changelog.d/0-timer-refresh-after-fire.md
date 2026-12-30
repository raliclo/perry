`timeout.refresh()` on a `setTimeout` timer that has fired starts it again, as
in Node: inside its own callback or any time later. It keeps the callback, the
arguments, the delay and the `ref`/`unref` state, and does nothing after
`clearTimeout`, `close` or dispose. Before, such a call did nothing. The
async_hooks `after` event of a timer or immediate comes before the microtasks
of its callback, and `hasRef()` of a timer that ended long ago stays right.
