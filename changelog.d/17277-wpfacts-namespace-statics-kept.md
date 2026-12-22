- **Faster whole-program facts on large programs.** The facts solve looked up
  a builtin namespace's description in the realm table by name on every
  store, and built an internal field name with `format!` on every emitter
  store check. The description is now kept per namespace and the field name
  is a literal. The facts are unchanged.
