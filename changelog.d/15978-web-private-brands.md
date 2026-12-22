- **Web target: private names belong to one class evaluation.** Two evaluations
  of one class expression shared their private names, so `A.has(B)` with
  `static has(o) { return #x in o; }` was true and `A`'s methods read `B`'s
  instances' private fields; and `#m in Object.create(instance)` was true for a
  private method or accessor, which was checked by prototype chain. A
  constructor now records the instances it initializes, per evaluation, and a
  private access or `#x in o` checks that record.
