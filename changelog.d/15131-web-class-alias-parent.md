- **A class extending an alias of a class on the web target.** On `--target web`,
  `const P = Base; class D extends P {}` left `D` without a parent: `super.m()`
  threw `(intermediate value).m is not a function`, and `D`'s statics and
  `instanceof Base` missed `Base`. The evaluated heritage, when it is a declared
  class's value, now becomes the class's parent for method lookup, `super`, its
  prototype and its class value (#15131).
