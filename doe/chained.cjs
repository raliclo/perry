"use strict";
function FiberNode(tag, pendingProps, key, mode) {
  this.tag = tag; this.key = key;
  this.sibling = this.child = this.return = this.stateNode = this.type = this.elementType = null;
  this.index = 0; this.refCleanup = this.ref = null; this.pendingProps = pendingProps;
  this.dependencies = this.memoizedState = this.updateQueue = this.memoizedProps = null;
  this.mode = mode; this.subtreeFlags = this.flags = 0; this.deletions = null;
  this.childLanes = this.lanes = 0; this.alternate = null;
}
var hasOwn = Object.prototype.hasOwnProperty, objectIs = Object.is;
function shallowEqual(objA, objB) {
  if (objectIs(objA, objB)) return !0;
  if ("object" !== typeof objA || null === objA || "object" !== typeof objB || null === objB) return !1;
  var keysA = Object.keys(objA), keysB = Object.keys(objB);
  if (keysA.length !== keysB.length) return !1;
  for (keysB = 0; keysB < keysA.length; keysB++) {
    var currentKey = keysA[keysB];
    if (!hasOwn.call(objB, currentKey) || !objectIs(objA[currentKey], objB[currentKey])) return !1;
  }
  return !0;
}
function createElement(type, config, children) {
  var propName, props = {}, key = null;
  if (null != config)
    for (propName in (void 0 !== config.key && (key = "" + config.key), config))
      hasOwn.call(config, propName) && "key" !== propName && "__self" !== propName && "__source" !== propName && (props[propName] = config[propName]);
  var childrenLength = arguments.length - 2;
  if (1 === childrenLength) props.children = children;
  return { $$typeof: 1, type: type, key: key, ref: null, props: props };
}
function readfirst(o) { return o.tag; }
function readlast(o) { return o.alternate; }
function storelast(o, v) { o.lanes = v; }
function storeptr(o, v) { o.memoizedProps = v; }
function copy(w, c) { w.flags = c.flags & 65011712; w.childLanes = c.childLanes; w.lanes = c.lanes; w.child = c.child; w.memoizedProps = c.memoizedProps; w.memoizedState = c.memoizedState; w.updateQueue = c.updateQueue; w.sibling = c.sibling; w.index = c.index; w.ref = c.ref; w.refCleanup = c.refCleanup; }
var A = [], B = [];
for (var i = 0; i < 8; i++) { A.push(new FiberNode(i, {}, null, 1)); B.push(new FiberNode(i, {}, "k", 1)); }
var el = createElement("a", { key: "k", msg: A[0], selected: false }), el2 = createElement("a", { key: "k", msg: A[0], selected: false });
var ga = { msg: A[0], selected: false }, gb = { msg: A[0], selected: false };
var ops = {
  loop(i) { return i; },
  readfirst(i) { return readfirst(A[i & 7]) },
  readlast(i) { return readlast(A[i & 7]) === null ? 1 : 0 },
  storelast(i) { storelast(A[i & 7], i & 15); return 1 },
  storeptr(i) { storeptr(A[i & 7], el); return 1 },
  copy(i) { copy(A[i & 7], B[i & 7]); return 1 },
  newFiber(i) { return new FiberNode(i, el, null, 1).tag },
  createEl2(i) { return createElement("a", { key: "k", msg: el, selected: i === 5 }).$$typeof },
  createElNull(i) { return createElement("a", null, "x").$$typeof },
  forin(i) { var n = 0; for (var k in ga) n += k.length; return n },
  hasown(i) { return hasOwn.call(ga, "msg") ? 1 : 0 },
  hasownvar(i) { return hasOwn.call(ga, i & 1 ? "msg" : "selected") ? 1 : 0 },
  is(i) { return objectIs(ga, i) ? 1 : 0 },
  keysProps(i) { return Object.keys(el.props).length },
  keysLit(i) { return Object.keys(ga).length },
  shallowEl(i) { return shallowEqual(el.props, el2.props) ? 1 : 0 },
  shallowLit(i) { return shallowEqual(ga, gb) ? 1 : 0 },
};
var f = ops[process.argv[2]], n = Number(process.argv[3]), r = 0;
for (var j = 0; j < n; j++) r += f(j);
console.log(r);
