Nine hand-written HIR walkers stopped at every `Expr` variant they did not
name, so an assignment, capture or read under one (`Math.sin(x = 1)`,
`Reflect.apply(() => { x = 5 }, …)`) went unseen: closures sharing a binding
written there kept capturing it by value, a closure write there left its
target an int32 local, `has_any_mutation` and `expr_contains_local_get`
answered "no", and the `perry/thread` worker check missed the write. Each now
descends the variants it does not handle through `perry_hir::walker`, whose
match is exhaustive.
