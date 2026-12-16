- **Feature detection accounts for `super.constructor`.** A function only ever
  called with `new` keeps a fresh `this`, so feature detection treats its
  sloppy `this` as never being the global object. A method whose home object
  inherits from such an instance reads the function back through
  `super.constructor`, and a detached call of it then saw the global object.
  The module-wide `.constructor` check now covers the `super.constructor`
  spelling the way it already covered `x.constructor` and
  `super["constructor"]` (#16407).
