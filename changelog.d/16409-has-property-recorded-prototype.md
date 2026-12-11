- **`in` / `Reflect.has` through a replaced prototype.** On an array, Map, Set,
  Date, Error, Promise or Temporal value whose prototype was replaced with
  `Object.setPrototypeOf`, `in` and `Reflect.has` run [[HasProperty]] on that
  prototype: a Proxy prototype answers through its `has` trap (its `get` trap
  no longer runs), and an inherited property whose value is `undefined` is
  present. `Reflect.has` continues an own miss on the prototype's
  [[HasProperty]] instead of reading the value (#16409).
