- **Object-literal methods no longer have their `this` rewritten (#12209).**
  A method in an object literal binds `this` from the call, like any other
  function, so the compiler no longer writes the new object into the method's
  closure, and the runtime no longer copies a method closure to give it a
  different `this` when it is called through `call`/`apply`/`bind`, an
  accessor, `super`, or an inherited lookup. The runtime functions that did the
  copying (`clone_closure_rebind_this`, `rebind_explicit_this`) are gone, along
  with the `PERRY_OBJECT_LITERAL_SHAPE_METHODS` switch.
