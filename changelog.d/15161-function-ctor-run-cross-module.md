- **Function constructors constructed from another module take the store
  run.** A function constructor's run of `this.k = v` stores writes its slots
  in place only when some module constructs it; a constructor exported and
  constructed only through an import (`import { F } from "./f"; new F()`) was
  not counted and fell back to the generic store path. Construction through
  an import binding, a rename, a default import or a re-export now counts.
