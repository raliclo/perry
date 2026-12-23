fix(stream): writes and an `end()` that wait when `destroy(err)` runs get `err` also before its `error` event, as with a slow `_destroy`. They got ERR_STREAM_DESTROYED.
