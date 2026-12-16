- **Compile time: the construct-only pre-scan resolves fewer modules.** The
  pre-scan that proves a function is only ever called with `new` cloned and
  resolved every module containing any `new <name>` expression, `new Map()`
  included. It now resolves a module only when some `new` callee shares its
  name with a function the module declares.
