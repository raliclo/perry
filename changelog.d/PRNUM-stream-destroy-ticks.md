fix(stream): `destroy()` emits `'error'` and `'close'` on the next tick, as Node does, not in a microtask. In a module, data pushed just before `destroy()` was lost, because `'close'` came first.
