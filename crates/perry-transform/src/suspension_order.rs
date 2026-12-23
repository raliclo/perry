//! Keep operands in source order around a suspension.
//!
//! The await and yield passes move a suspending operand to a statement before
//! the expression, ahead of any operand still inside it. The operands to its
//! left run first (`f(a(), await b())` calls `a` before `b`), so they move to
//! temps ahead of it.

use perry_hir::types::{LocalId, Type};
use perry_hir::walker::walk_expr_children;
use perry_hir::{ArrayElement, CallArg, Expr, Stmt};

/// One operand: a value, or a spread whose iteration is part of evaluating it.
struct Operand<'a> {
    expr: &'a mut Expr,
    spread: bool,
}

fn values<'a>(exprs: impl IntoIterator<Item = &'a mut Expr>) -> Vec<Operand<'a>> {
    exprs
        .into_iter()
        .map(|expr| Operand {
            expr,
            spread: false,
        })
        .collect()
}

/// The operands whose values an expression consumes, in evaluation order.
/// Callees, receivers and assignment targets are references, not values
/// (see [`reference_parts`]).
fn operands(expr: &mut Expr) -> Vec<Operand<'_>> {
    match expr {
        Expr::Call { args, .. }
        | Expr::RegionCall { args, .. }
        | Expr::New { args, .. }
        | Expr::NewDynamic { args, .. }
        | Expr::NativeMethodCall { args, .. }
        | Expr::StaticMethodCall { args, .. }
        | Expr::SuperMethodCall { args, .. }
        | Expr::ObjectSuperMethodCall { args, .. }
        | Expr::SuperCall(args, _)
        | Expr::Array(args, _)
        | Expr::DateNew(args)
        | Expr::DateUtc(args)
        | Expr::MathMin(args)
        | Expr::MathMax(args)
        | Expr::MathHypot(args)
        | Expr::PathJoin(args) => values(args),
        Expr::CallSpread { args, .. }
        | Expr::NewDynamicSpread { args, .. }
        | Expr::SuperMethodCallSpread { args, .. }
        | Expr::SuperCallSpread(args) => args
            .iter_mut()
            .map(|arg| {
                let spread = matches!(arg, CallArg::Spread(_));
                let (CallArg::Expr(expr) | CallArg::Spread(expr)) = arg;
                Operand { expr, spread }
            })
            .collect(),
        Expr::ArraySpread(items) => items
            .iter_mut()
            .filter_map(|item| {
                let spread = matches!(item, ArrayElement::Spread(_));
                match item {
                    ArrayElement::Expr(expr) | ArrayElement::Spread(expr) => {
                        Some(Operand { expr, spread })
                    }
                    ArrayElement::Hole => None,
                }
            })
            .collect(),
        Expr::ObjectAssign { target, sources } => {
            values(std::iter::once(target.as_mut()).chain(sources))
        }
        Expr::Object(props) => values(props.iter_mut().map(|(_, value)| value)),
        Expr::Binary { left, right, .. } | Expr::Compare { left, right, .. } => {
            values([left.as_mut(), right.as_mut()])
        }
        _ => Vec::new(),
    }
}

/// What the call forms whose operands are not all plain arguments evaluate
/// before them: a spread call's callee, a native receiver, a `super` key.
fn reference_parts(expr: &mut Expr) -> Vec<&mut Expr> {
    match expr {
        Expr::CallSpread { callee, .. } => match callee.as_mut() {
            Expr::PropertyGet { object, .. } => vec![object],
            Expr::IndexGet { object, index, .. } => vec![object, index],
            Expr::ObjectSuperPropertyGet {
                home,
                key,
                receiver,
            } => vec![home, key, receiver],
            callee => vec![callee],
        },
        Expr::NewDynamicSpread { callee, .. } => vec![callee],
        Expr::NativeMethodCall {
            object: Some(object),
            ..
        } => vec![object],
        Expr::ObjectSuperMethodCall {
            home,
            key,
            receiver,
            ..
        } => vec![home, key, receiver],
        _ => Vec::new(),
    }
}

/// Does the call read its method off an object, after that object and before
/// its arguments? The read can run a getter, and it stays in the call.
fn reads_a_method(expr: &Expr) -> bool {
    match expr {
        Expr::CallSpread { callee, .. } => matches!(
            callee.as_ref(),
            Expr::PropertyGet { .. } | Expr::IndexGet { .. } | Expr::ObjectSuperPropertyGet { .. }
        ),
        Expr::StaticMethodCall { .. }
        | Expr::SuperMethodCall { .. }
        | Expr::SuperMethodCallSpread { .. }
        | Expr::ObjectSuperMethodCall { .. } => true,
        _ => false,
    }
}

/// How a reference part keeps its place ahead of operands that move.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    /// Evaluated later it is the same.
    Stays,
    /// It is a value, so it moves to a temp ahead of them.
    Moves,
    /// Codegen may need its written form: then the operands do not move.
    Unknown,
}

fn place(part: &Expr, written: &[LocalId]) -> Place {
    // `a.b[c]` moves when `a` can. A member of a global keeps its spelling.
    let mut root = part;
    let mut depth = 0;
    while let Expr::PropertyGet { object, .. } | Expr::IndexGet { object, .. } = root {
        root = object;
        depth += 1;
    }
    let place = match root {
        Expr::LocalGet(id) if written.contains(id) => Place::Moves,
        Expr::LocalGet(_) => Place::Stays,
        Expr::GlobalGet(_) | Expr::ExternFuncRef { .. } => {
            let member = matches!(part, Expr::PropertyGet { .. }) && depth == 1;
            return if depth == 0 || member {
                Place::Stays
            } else {
                Place::Moves
            };
        }
        Expr::Call { .. }
        | Expr::CallSpread { .. }
        | Expr::New { .. }
        | Expr::NewDynamic { .. }
        | Expr::StaticMethodCall { .. }
        | Expr::Array(..)
        | Expr::Object(..)
        | Expr::Conditional { .. }
        | Expr::Logical { .. }
        | Expr::Binary { .. }
        | Expr::Sequence(_)
        | Expr::Await(..)
        | Expr::Yield { .. }
        | Expr::LocalSet(..)
        | Expr::Update { .. } => Place::Moves,
        _ if is_fixed(root) => Place::Stays,
        _ => Place::Unknown,
    };
    if depth > 0 && place == Place::Stays {
        Place::Moves
    } else {
        place
    }
}

fn collect_written(expr: &Expr, written: &mut Vec<LocalId>) {
    if let Expr::LocalSet(id, _) | Expr::Update { id, .. } = expr {
        written.push(*id);
    }
    walk_expr_children(expr, &mut |child| collect_written(child, written));
}

/// Nothing but the suspension itself happens in evaluating it.
fn is_silent(expr: &Expr) -> bool {
    match expr {
        Expr::LocalGet(_) => true,
        Expr::Await(..) | Expr::Array(..) | Expr::Object(_) => every_child(expr, is_silent),
        _ => is_fixed(expr),
    }
}

fn every_child(expr: &Expr, holds: fn(&Expr) -> bool) -> bool {
    let mut all = true;
    walk_expr_children(expr, &mut |child| all = all && holds(child));
    all
}

/// Where each reference part goes when the first `last` operands move, or
/// `None` when the call has to keep its operands where they are.
fn plan_reference(expr: &mut Expr, last: usize, suspends: fn(&Expr) -> bool) -> Option<Vec<Place>> {
    // The method read stays behind the operands. That is a loss when the
    // suspension leaves nothing else to put in order.
    if reads_a_method(expr)
        && operands(expr)
            .iter()
            .all(|operand| !suspends(operand.expr) || is_silent(operand.expr))
    {
        return None;
    }
    let mut written = Vec::new();
    for operand in &operands(expr)[..last] {
        collect_written(operand.expr, &mut written);
    }
    // Native dispatch reads the static form of its receiver.
    let native = matches!(expr, Expr::NativeMethodCall { .. });
    let places: Vec<Place> = reference_parts(expr)
        .iter()
        .map(|part| place(part, &written))
        .collect();
    let blocked = |place: &Place| match place {
        Place::Stays => false,
        Place::Moves => native,
        Place::Unknown => true,
    };
    (!places.iter().any(blocked)).then_some(places)
}

/// Evaluating it later gives the same value and is not observable. A literal
/// of such values stays too: a native call may need its written form.
fn is_fixed(expr: &Expr) -> bool {
    if let Expr::Object(_) | Expr::Array(..) = expr {
        return every_child(expr, is_fixed);
    }
    matches!(
        expr,
        Expr::Undefined
            | Expr::Null
            | Expr::Bool(_)
            | Expr::Number(_)
            | Expr::Integer(_)
            | Expr::BigInt(_)
            | Expr::String(_)
            | Expr::WtfString(_)
            | Expr::EnumMember { .. }
            | Expr::FuncRef(_)
            | Expr::ClassRef(_)
            | Expr::Closure { .. }
            | Expr::This
    )
}

/// Move every operand that precedes the last suspending one into a temp.
/// `hoist` is the pass's own full expression hoist.
pub(crate) fn spill_before_suspension(
    expr: &mut Expr,
    next_id: &mut LocalId,
    hoisted: &mut Vec<Stmt>,
    suspends: fn(&Expr) -> bool,
    hoist: fn(&mut Expr, &mut LocalId, &mut Vec<Stmt>),
) {
    let Some(last) = operands(expr)
        .iter()
        .rposition(|operand| suspends(operand.expr))
    else {
        return;
    };
    // A spread is iterated where it stands, and that can throw: it is never
    // the same later.
    let stays = |operand: &Operand<'_>| !operand.spread && is_fixed(operand.expr);
    if operands(expr)[..last].iter().all(stays) {
        return;
    }
    let Some(places) = plan_reference(expr, last, suspends) else {
        return;
    };
    let mut store = |expr: &mut Expr, spread: bool| {
        let first_temp = *next_id;
        hoist(expr, next_id, hoisted);
        // A temp of the hoist itself is already written once, in order.
        if !spread && matches!(expr, Expr::LocalGet(id) if *id >= first_temp) {
            return;
        }
        let mut value = std::mem::replace(expr, Expr::Undefined);
        if spread {
            value = Expr::ArraySpread(vec![ArrayElement::Spread(value)]);
        }
        let id = *next_id;
        *next_id += 1;
        hoisted.push(Stmt::Let {
            lexical: false,
            byte_offset: 0, /*HPOS*/
            id,
            name: format!("__operand_{id}"),
            ty: Type::Any,
            mutable: false,
            init: Some(value),
        });
        *expr = Expr::LocalGet(id);
    };
    for (part, place) in reference_parts(expr).into_iter().zip(places) {
        if place == Place::Moves {
            store(part, false);
        }
    }
    for operand in &mut operands(expr)[..last] {
        if !stays(operand) {
            store(operand.expr, operand.spread);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_await(expr: &Expr) -> bool {
        matches!(expr, Expr::Await(..))
    }

    fn hoist(expr: &mut Expr, next_id: &mut LocalId, hoisted: &mut Vec<Stmt>) {
        spill_before_suspension(expr, next_id, hoisted, is_await, hoist);
    }

    fn call(id: u32) -> Expr {
        Expr::Call {
            callee: Box::new(Expr::FuncRef(id)),
            args: Vec::new(),
            type_args: Vec::new(),
            byte_offset: 0,
            byte_end: 0,
            callee_text: None,
        }
    }

    #[test]
    fn only_operands_before_the_suspension_move() {
        let awaited = Expr::Await(Box::new(Expr::Integer(1)), 0);
        let mut array = Expr::Array(
            vec![
                call(1),
                Expr::Integer(2),
                Expr::LocalGet(3),
                awaited,
                call(4),
            ],
            Default::default(),
        );
        let (mut next_id, mut hoisted) = (100, Vec::new());
        hoist(&mut array, &mut next_id, &mut hoisted);
        assert!(
            matches!(
                hoisted.as_slice(),
                [
                    Stmt::Let {
                        id: 100,
                        init: Some(Expr::Call { .. }),
                        ..
                    },
                    Stmt::Let {
                        id: 101,
                        init: Some(Expr::LocalGet(3)),
                        ..
                    },
                ]
            ),
            "{hoisted:?}"
        );
        let Expr::Array(items, _) = &array else {
            unreachable!()
        };
        assert!(
            matches!(
                items.as_slice(),
                [
                    Expr::LocalGet(100),
                    Expr::Integer(2),
                    Expr::LocalGet(101),
                    Expr::Await(..),
                    Expr::Call { .. },
                ]
            ),
            "{items:?}"
        );
    }

    /// A spread is iterated where it stands, so its values are copied.
    #[test]
    fn a_spread_before_the_suspension_is_iterated_first() {
        let awaited = Expr::Await(Box::new(Expr::Integer(1)), 0);
        let mut spread_call = Expr::CallSpread {
            callee: Box::new(Expr::FuncRef(1)),
            args: vec![
                CallArg::Spread(Expr::LocalGet(3)),
                CallArg::Expr(call(2)),
                CallArg::Expr(awaited),
            ],
            type_args: Vec::new(),
            byte_offset: 0,
            byte_end: 0,
            callee_text: None,
        };
        let (mut next_id, mut hoisted) = (100, Vec::new());
        hoist(&mut spread_call, &mut next_id, &mut hoisted);
        let [Stmt::Let {
            id: 100,
            init: Some(Expr::ArraySpread(copy)),
            ..
        }, Stmt::Let {
            id: 101,
            init: Some(Expr::Call { .. }),
            ..
        }] = hoisted.as_slice()
        else {
            panic!("{hoisted:?}");
        };
        assert!(matches!(
            copy.as_slice(),
            [ArrayElement::Spread(Expr::LocalGet(3))]
        ));
        let Expr::CallSpread { args, .. } = &spread_call else {
            unreachable!()
        };
        assert!(
            matches!(
                args.as_slice(),
                [
                    CallArg::Spread(Expr::LocalGet(100)),
                    CallArg::Expr(Expr::LocalGet(101)),
                    CallArg::Expr(Expr::Await(..)),
                ]
            ),
            "{args:?}"
        );
    }

    /// `Math.max(a(), await 1)` and other calls the runtime implements.
    #[test]
    fn a_native_calls_operands_move_and_fixed_literals_stay() {
        let mut native = Expr::MathMax(vec![
            Expr::Object(vec![("k".to_string(), Expr::Integer(1))]),
            call(1),
            Expr::Await(Box::new(Expr::Integer(1)), 0),
        ]);
        let (mut next_id, mut hoisted) = (100, Vec::new());
        hoist(&mut native, &mut next_id, &mut hoisted);
        assert_eq!(hoisted.len(), 1, "{hoisted:?}");
        let Expr::MathMax(args) = &native else {
            unreachable!()
        };
        assert!(
            matches!(
                args.as_slice(),
                [Expr::Object(_), Expr::LocalGet(100), Expr::Await(..)]
            ),
            "{args:?}"
        );
    }

    /// `super.m(a(), await 1)`: the home object, key and receiver stay.
    #[test]
    fn a_super_calls_arguments_move() {
        let mut call_super = Expr::ObjectSuperMethodCall {
            home: Box::new(Expr::LocalGet(1)),
            key: Box::new(Expr::String("m".to_string())),
            receiver: Box::new(Expr::This),
            args: vec![call(1), Expr::Await(Box::new(Expr::Integer(1)), 0)],
            byte_offset: 0,
        };
        let (mut next_id, mut hoisted) = (100, Vec::new());
        hoist(&mut call_super, &mut next_id, &mut hoisted);
        assert_eq!(hoisted.len(), 1, "{hoisted:?}");
        let Expr::ObjectSuperMethodCall { home, args, .. } = &call_super else {
            unreachable!()
        };
        assert!(matches!(home.as_ref(), Expr::LocalGet(1)));
        assert!(matches!(
            args.as_slice(),
            [Expr::LocalGet(100), Expr::Await(..)]
        ));
    }

    fn member(object: Expr, property: &str) -> Expr {
        Expr::PropertyGet {
            object: Box::new(object),
            property: property.to_string(),
            byte_offset: 0,
            byte_end: 0,
        }
    }

    fn spread_call(callee: Expr, args: Vec<CallArg>) -> Expr {
        Expr::CallSpread {
            callee: Box::new(callee),
            args,
            type_args: Vec::new(),
            byte_offset: 0,
            byte_end: 0,
            callee_text: None,
        }
    }

    /// `await g()`, whose call is observable, and `await 0`, which is not.
    fn awaits(expr: Expr) -> CallArg {
        CallArg::Expr(Expr::Await(Box::new(expr), 0))
    }

    fn stored(expr: &mut Expr) -> Vec<Expr> {
        let (mut next_id, mut hoisted) = (100, Vec::new());
        hoist(expr, &mut next_id, &mut hoisted);
        hoisted
            .into_iter()
            .map(|stmt| match stmt {
                Stmt::Let {
                    init: Some(init), ..
                } => init,
                other => panic!("{other:?}"),
            })
            .collect()
    }

    /// `getFn()(...[a()], await 0)`: `getFn` runs before `a`.
    #[test]
    fn a_callee_or_receiver_is_stored_before_the_arguments() {
        for (callee, tail) in [(call(1), Expr::Integer(0)), (member(call(1), "m"), call(9))] {
            let mut expr = spread_call(callee, vec![CallArg::Expr(call(2)), awaits(tail)]);
            let stored = stored(&mut expr);
            assert!(
                matches!(
                    stored.as_slice(),
                    [Expr::Call { callee: first, .. }, Expr::Call { callee: second, .. }]
                        if matches!(**first, Expr::FuncRef(1)) && matches!(**second, Expr::FuncRef(2))
                ),
                "{stored:?}"
            );
        }
    }

    /// These calls keep every operand: the order they have without the spill is
    /// the better one, or a part cannot move.
    #[test]
    fn a_call_whose_reference_cannot_be_ordered_keeps_its_operands() {
        let args = |tail| vec![CallArg::Expr(call(2)), awaits(tail)];
        let native = Expr::NativeMethodCall {
            byte_offset: 0,
            module: "m".into(),
            class_name: None,
            object: Some(Box::new(call(1))),
            method: "f".into(),
            args: vec![call(2), Expr::Await(Box::new(call(9)), 0)],
        };
        for mut expr in [
            // A getter for `m` would run after `a()`, and `await 0` is silent.
            spread_call(member(Expr::LocalGet(3), "m"), args(Expr::Integer(0))),
            native,
            spread_call(member(Expr::ProcessEnv, "m"), args(call(9))),
        ] {
            assert!(stored(&mut expr).is_empty(), "{expr:?}");
        }
    }

    /// `f(...[f = g], await 0)` calls the old `f`.
    #[test]
    fn a_callee_local_the_arguments_write_is_stored() {
        let write = Expr::LocalSet(3, Box::new(Expr::FuncRef(2)));
        let mut expr = spread_call(
            Expr::LocalGet(3),
            vec![CallArg::Expr(write), awaits(Expr::Integer(0))],
        );
        assert!(matches!(
            stored(&mut expr).as_slice(),
            [Expr::LocalGet(3), Expr::LocalSet(3, _)]
        ));
    }

    /// `f(...null, a(), await 0)` throws before `a` runs.
    #[test]
    fn a_constant_spread_is_iterated_in_place() {
        let mut expr = spread_call(
            Expr::LocalGet(3),
            vec![
                CallArg::Spread(Expr::Null),
                CallArg::Expr(call(2)),
                awaits(Expr::Integer(0)),
            ],
        );
        assert!(matches!(
            stored(&mut expr).as_slice(),
            [Expr::ArraySpread(_), Expr::Call { .. }]
        ));
    }

    #[test]
    fn operands_without_a_suspension_stay() {
        let mut array = Expr::Array(vec![call(1), call(2)], Default::default());
        let (mut next_id, mut hoisted) = (100, Vec::new());
        hoist(&mut array, &mut next_id, &mut hoisted);
        assert!(hoisted.is_empty() && next_id == 100);
    }
}
