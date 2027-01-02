//! Async functions and generators of interpreted code. The parity case
//! `language/async/interpreted-async.ts` runs the same bodies against Node.

use super::*;

macro_rules! cases_test {
    ($run:ident, $name:ident, $body:expr, $expected:expr) => {
        #[test]
        fn $name() {
            assert_eq!($run($body), $expected);
        }
    };
}

cases_test!(
    run_settled,
    await_values,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { return [await 1, await tick(2), await { then(r) { r(3); } }, await undefined].join(); })();"##,
    "1,2,3,"
);
cases_test!(
    run_settled,
    runs_synchronously_up_to_the_first_await,
    r##"const log = []; const f = async () => { log.push("a"); await 0; log.push("c"); }; const p = f(); log.push("b"); return p.then(() => log.join());"##,
    "a,b,c"
);
cases_test!(
    run_settled,
    returns_a_promise,
    r##"const f = async () => 1; const p = f(); return [p instanceof Promise, Object.prototype.toString.call(f), typeof f, f.length].join();"##,
    "true,[object AsyncFunction],function,0"
);
cases_test!(
    run_settled,
    throw_rejects,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = async () => { throw new TypeError("no"); }; try { await f(); } catch (e) { return e.name + e.message; } })();"##,
    "TypeErrorno"
);
cases_test!(
    run_settled,
    rejection_is_caught,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { try { await fail("x"); } catch (e) { return e.message; } finally { log.push(1); } })();"##,
    "x"
);
cases_test!(
    run_settled,
    uncaught_rejection_rejects_the_call,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { await fail("out"); })();"##,
    "Error: out"
);
cases_test!(
    run_settled,
    parameter_error_rejects,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = async (a = (() => { throw new Error("param"); })()) => a; let p; try { p = f(); } catch (e) { return "sync"; } return p.catch((e) => e.message); })();"##,
    "param"
);
cases_test!(
    run_settled,
    return_of_a_promise_is_adopted,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = async () => tick(5); return (await f()) + 1; })();"##,
    "6"
);
cases_test!(
    run_settled,
    return_of_a_rejection,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = async () => { try { return fail("late"); } catch (e) { return "caught"; } }; return f().catch((e) => e.message); })();"##,
    "late"
);
cases_test!(
    run_settled,
    return_await_in_try,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = async () => { try { return await fail("late"); } catch (e) { return "caught"; } }; return f(); })();"##,
    "caught"
);
cases_test!(
    run_settled,
    order_of_jobs,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = async (n) => { log.push(n + 1); await 0; log.push(n + 2); await tick(); log.push(n + 3); }; const a = f("a"), b = f("b"); Promise.resolve().then(() => log.push("p1")).then(() => log.push("p2")); await a; await b; return log.join(); })();"##,
    "a1,b1,a2,b2,p1,a3,b3,p2"
);
cases_test!(
    run_settled,
    operands_before_an_await_are_kept,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { let x = 1; const f = async () => { x = 10; return 5; }; const a = x + (await f()); let y = 1; y += await (async () => { y = 100; return 1; })(); return a + "," + y; })();"##,
    "6,2"
);
cases_test!(
    run_settled,
    order_of_operands,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const t = (v) => (log.push(v), v); const r = [t(1), await tick(t(2)), t(3), ...[t(4)], ...(await tick([t(5)]))]; return log.join() + "|" + r.join(); })();"##,
    "1,2,3,4,5|1,2,3,4,5"
);
cases_test!(
    run_settled,
    spread_before_an_await,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const it = function* () { log.push("spread"); yield 1; }; const r = Math.max(...it(), (log.push("arg"), await tick(3)), 2); return r + log.join(); })();"##,
    "3spread,arg"
);
cases_test!(
    run_settled,
    object_literal,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const k = "k"; const a = 1; const o = { a, [await tick(k)]: await tick(2), ...{ s: 3 }, ...(await tick({ t: 4 })), f: () => 1, get g() { return 5; }, m() { return this.a; }, last: await 6 }; return JSON.stringify(o) + o.f.name + o.m(); })();"##,
    "{\"a\":1,\"k\":2,\"s\":3,\"t\":4,\"g\":5,\"last\":6}f1"
);
cases_test!(
    run_settled,
    template_literals,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { let n = 0; const o = { toString() { return "o" + ++n; } }; return `${o}-${await tick(o)}-${o}`; })();"##,
    "o1-o2-o3"
);
cases_test!(
    run_settled,
    logical_operators,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { return [false && (await fail("no")), 0 || (await tick(2)), null ?? (await tick(3)), 1 ?? (await fail("no")), (await tick(1)) && 4].join(); })();"##,
    "false,2,3,1,4"
);
cases_test!(
    run_settled,
    conditional,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { return [(await tick(true)) ? await tick("y") : await fail("n"), false ? await fail("y") : "n"].join(); })();"##,
    "y,n"
);
cases_test!(
    run_settled,
    sequence_and_comma,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { let a; const r = (a = await tick(1), a + 1, await tick(a + 2)); return r; })();"##,
    "3"
);
cases_test!(
    run_settled,
    assignment_targets,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const o = { n: 1, a: [1, 2] }; let i = 0; o.a[i++] = await tick(9); o.a[i++] += await tick(5); o["n"] *= await tick(7); return JSON.stringify(o) + i; })();"##,
    "{\"n\":7,\"a\":[9,7]}2"
);
cases_test!(
    run_settled,
    logical_assignment,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const o = { a: 0, b: 1, c: null }; o.a ||= await tick(5); o.b ||= await fail("no"); o.c ??= await tick(6); o.b &&= await tick(7); return JSON.stringify(o); })();"##,
    "{\"a\":5,\"b\":7,\"c\":6}"
);
cases_test!(
    run_settled,
    destructuring_of_an_await,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const { a, ...rest } = await tick({ a: 1, b: 2 }); const [x, ...y] = await tick([1, 2, 3]); let p, q; ({ p, q } = await tick({ p: 7, q: 8 })); [p, q] = [q, await tick(p)]; return JSON.stringify([a, rest, x, y, p, q]); })();"##,
    "[1,{\"b\":2},1,[2,3],8,7]"
);
cases_test!(
    run_settled,
    method_calls_keep_this,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const o = { n: 2, m(x) { return this.n + x; }, async am(x) { await 0; return this.n * x; } }; return [o.m(await tick(3)), await o.am(4), o["m"](await tick(1)), (await tick(o)).m(5)].join(); })();"##,
    "5,8,3,7"
);
cases_test!(
    run_settled,
    optional_chains,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const o = { a: { f(x) { return this === o.a && x; } } }; return [o?.a?.f(await tick(1)), o.b?.f(await fail("no")), o.a.g?.(await fail("no")), (await tick(null))?.x.y, o.a?.f?.(await tick(2)), (await tick(o))?.["a"].f(3)].join(); })();"##,
    "1,,,,2,3"
);
cases_test!(
    run_settled,
    new_with_awaited_arguments,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { class P { constructor(...a) { this.a = a; } } const e = new Error(await tick("msg")); return new P(1, await tick(2), ...(await tick([3]))).a.join() + e.message + new (await tick(P))(4).a; })();"##,
    "1,2,3msg4"
);
cases_test!(
    run_settled,
    super_and_this,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { class P { async m(x) { await 0; return "P" + x; } } class C extends P { #p = 5; async m(x) { const r = await super.m(await tick(x)); return r + this.#p + (await (async () => this.#p + 1)()); } } return new C().m(1); })();"##,
    "P156"
);
cases_test!(
    run_settled,
    arrow_awaits_in_a_constructor,
    r##"class P { constructor(v) { this.v = v; } } class C extends P { constructor() { let done; const later = async () => { await 0; return this.v; }; super(8); this.later = later(); } } return new C().later;"##,
    "8"
);
cases_test!(
    run_settled,
    arguments_and_new_target,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { async function f() { await 0; return arguments.length + "" + arguments[1] + new.target; } return f(1, 2); })();"##,
    "22undefined"
);
cases_test!(
    run_settled,
    loops,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { let s = ""; for (let i = 0; i < 5; i++) { if (i === 1) continue; if (i === 4) break; s += await tick(i); } let n = 0; while ((await tick(n)) < 3) n++; do { n--; await 0; } while (n > 1); for (const k in { a: 1, b: 2 }) s += (await tick(k)); return s + n; })();"##,
    "023ab1"
);
cases_test!(
    run_settled,
    loop_closures,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = []; for (let i = 0; i < 3; i++) { f.push(() => i); await 0; } return f.map((g) => g()).join(); })();"##,
    "0,1,2"
);
cases_test!(
    run_settled,
    labels,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { let s = ""; outer: for (const a of [1, 2, 3]) { for (const b of [1, 2, 3]) { await 0; if (b === 2) continue outer; if (a === 3) break outer; s += a + "" + b + " "; } } block: { await 0; if (s) break block; s = "never"; } return s; })();"##,
    "11 21 "
);
cases_test!(
    run_settled,
    switch_statement,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = async (v) => { let s = ""; switch (await tick(v)) { case 1: s += "one"; case await tick(2): s += "two"; await 0; break; default: s += "other"; case 9: s += "nine"; } return s; }; return [await f(1), await f(2), await f(3), await f(9)].join(); })();"##,
    "onetwo,two,othernine,nine"
);
cases_test!(
    run_settled,
    try_catch_finally,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = async (how) => { try { await 0; if (how === "throw") throw new Error("t"); if (how === "return") return "r"; log.push("body"); } catch (e) { await 0; log.push("catch " + e.message); return "c"; } finally { await 0; log.push("finally"); } return "end"; }; return [await f(), await f("throw"), await f("return")].join() + log.join(); })();"##,
    "end,c,rbody,finally,catch t,finally,finally"
);
cases_test!(
    run_settled,
    finally_overrides,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = async () => { try { throw new Error("a"); } finally { await 0; return "won"; } }; const g = async () => { for (;;) { try { return "lost"; } finally { await 0; break; } } return "after"; }; return (await f()) + (await g()); })();"##,
    "wonafter"
);
cases_test!(
    run_settled,
    finally_rethrows,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = async () => { try { await fail("orig"); } finally { await 0; log.push("f"); } }; try { await f(); } catch (e) { return e.message + log; } })();"##,
    "origf"
);
cases_test!(
    run_settled,
    nested_finally_with_jumps,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { for (const v of [1, 2, 3]) { try { try { await 0; if (v === 1) continue; if (v === 3) break; log.push("b" + v); } finally { await 0; log.push("i" + v); } } finally { log.push("o" + v); } } return log.join(); })();"##,
    "i1,o1,b2,i2,o2,i3,o3"
);
cases_test!(
    run_settled,
    catch_scope,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const e = "outer"; try { await fail("inner"); } catch ({ message: e }) { await 0; log.push(e); } return e + log; })();"##,
    "outerinner"
);
cases_test!(
    run_settled,
    block_scopes,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { let x = 1; { let x = 2; await 0; log.push(x); { const x = 3; await 0; log.push(x, h()); function h() { return x + 1; } } log.push(x); } return x + "," + log.join(); })();"##,
    "1,2,3,4,2"
);
cases_test!(
    run_settled,
    for_of_with_await_closes,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const it = { [Symbol.iterator]() { let n = 0; return { next: () => ({ value: n++, done: false }), return() { log.push("closed"); return {}; } }; } }; for (const v of it) { await 0; if (v === 1) break; } try { for (const v of it) { await fail("b"); } } catch (e) { log.push(e.message); } const f = async () => { for (const v of it) { await 0; return v; } }; return (await f()) + log.join(); })();"##,
    "0closed,closed,b,closed"
);
cases_test!(
    run_settled,
    for_await_of_promises,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { for await (const v of [tick(1), 2, tick(3)]) log.push(v); return log.join(); })();"##,
    "1,2,3"
);
cases_test!(
    run_settled,
    for_await_of_an_async_iterator,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const it = { [Symbol.asyncIterator]() { let n = 0; return { async next() { return { value: n, done: n++ > 3 }; }, async return() { log.push("closed"); return {}; } }; } }; for await (const v of it) { if (v === 2) break; log.push(v); } try { for await (const v of it) throw new Error("b"); } catch (e) { log.push(e.message); } for await (const v of it) log.push(v); return log.join(); })();"##,
    "0,1,closed,closed,b,0,1,2,3"
);
cases_test!(
    run_settled,
    direct_eval,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { let a = 3; const r = eval("a + 1") + (await tick(1)); eval("a = 7"); await 0; return r + "," + a; })();"##,
    "5,7"
);
cases_test!(
    run_settled,
    many_awaits_in_parallel,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = async (n) => { let s = 0; for (let i = 0; i < n; i++) s += await tick(i); return s; }; return (await Promise.all([f(10), f(20), f(30)])).join(); })();"##,
    "45,190,435"
);
cases_test!(
    run_settled,
    async_methods_of_literals,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const o = { async a() { return await tick(this.v); }, v: 4, async *g() { yield await tick(this.v); } }; return (await o.a()) + "" + (await o.g().next()).value; })();"##,
    "44"
);
cases_test!(
    run_settled,
    async_function_cannot_be_new,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = async () => {}; async function g() {} const r = []; for (const x of [f, g]) { try { new x(); } catch (e) { r.push(e.name); } } return r + ("prototype" in g); })();"##,
    "TypeError,TypeErrorfalse"
);
cases_test!(
    run_settled,
    with_statement,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { const f = new Function("o", "tick", "return (async function () { with (o) { x = await tick(x + 1); return x + y; } })()"); const o = { x: 1, y: 5 }; return (await f(o, tick)) + "," + o.x; })();"##,
    "7,2"
);
cases_test!(
    run_settled,
    class_with_awaited_parts,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { class A extends (await tick(Array)) { [await tick("k")]() { return "m"; } } const B = class { static [await tick("s")] = 3; }; return new A().k() + B.s; })();"##,
    "m3"
);
cases_test!(
    run_settled,
    generator_basics,
    r##"const log = []; function* g(a) { log.push("start"); const b = yield a + 1; log.push(b); const c = yield b * 2; return c; } const i = g(1); log.push("made"); const r = [i.next("ignored"), i.next(5), i.next(7), i.next()]; return JSON.stringify(r) + log.join();"##,
    "[{\"value\":2,\"done\":false},{\"value\":10,\"done\":false},{\"value\":7,\"done\":true},{\"done\":true}]made,start,5"
);
cases_test!(
    run_settled,
    generator_objects,
    r##"const log = []; function* g() {} const i = g(); return [i[Symbol.iterator]() === i, i instanceof g, Object.prototype.toString.call(i), Object.getPrototypeOf(i) === g.prototype, typeof i.next].join();"##,
    "true,true,[object Generator],true,function"
);
cases_test!(
    run_settled,
    generator_in_iteration,
    r##"const log = []; const g = function* (n) { for (let i = 0; i < n; i++) yield i; }; const [a, ...b] = g(4); let s = 0; for (const v of g(5)) s += v; return [a, b, s, [...g(3)], Math.max(...g(4)), Array.from(g(2)), new Set(g(2)).size].join();"##,
    "0,1,2,3,10,0,1,2,3,0,1,2"
);
cases_test!(
    run_settled,
    generator_return_runs_finally,
    r##"const log = []; function* g() { try { yield 1; yield 2; } finally { log.push("f"); yield "from finally"; } } const i = g(); return JSON.stringify([i.next(), i.return(9), i.next(), i.next()]) + log.join();"##,
    "[{\"value\":1,\"done\":false},{\"value\":\"from finally\",\"done\":false},{\"value\":9,\"done\":true},{\"done\":true}]f"
);
cases_test!(
    run_settled,
    generator_throw,
    r##"const log = []; function* g() { for (;;) { try { yield "y"; } catch (e) { yield "caught " + e; } } } const i = g(); const r = [i.next(), i.throw("a"), i.next()]; function* h() { yield 1; } const j = h(); j.next(); try { j.throw(new Error("out")); } catch (e) { r.push(e.message); } r.push(j.next()); return JSON.stringify(r);"##,
    "[{\"value\":\"y\",\"done\":false},{\"value\":\"caught a\",\"done\":false},{\"value\":\"y\",\"done\":false},\"out\",{\"done\":true}]"
);
cases_test!(
    run_settled,
    generator_not_started,
    r##"const log = []; function* g() { log.push("ran"); yield 1; } const a = g(), b = g(); const r = [a.return(5), a.next()]; try { b.throw(new Error("early")); } catch (e) { r.push(e.message); } r.push(b.next()); return JSON.stringify(r) + log.length;"##,
    "[{\"value\":5,\"done\":true},{\"done\":true},\"early\",{\"done\":true}]0"
);
cases_test!(
    run_settled,
    generator_already_running,
    r##"const log = []; let i; function* g() { try { i.next(); } catch (e) { yield e.name; } } i = g(); return i.next().value;"##,
    "TypeError"
);
cases_test!(
    run_settled,
    yield_in_expressions,
    r##"const log = []; function* g() { const o = { a: yield 1, b: [yield 2, (yield 3) + (yield 4)] }; return JSON.stringify(o) + `${yield 5}` + ((yield 6) ? yield 7 : 0); } const i = g(); let r = i.next(), n = 10; const seen = []; while (!r.done) { seen.push(r.value); r = i.next(n++); } return seen.join() + r.value;"##,
    "1,2,3,4,5,6,7{\"a\":10,\"b\":[11,25]}1416"
);
cases_test!(
    run_settled,
    yield_star,
    r##"const log = []; function* inner() { try { const x = yield "i1"; log.push(x); yield "i2"; return "result"; } finally { log.push("inner done"); } } function* g() { const r = yield* inner(); yield r; yield* [1, 2]; yield* "ab"; } const i = g(); const out = [i.next().value, i.next("sent").value]; for (const v of i) out.push(v); return out.join() + "|" + log.join();"##,
    "i1,i2,result,1,2,a,b|sent,inner done"
);
cases_test!(
    run_settled,
    yield_star_return_and_throw,
    r##"const log = []; function* inner() { try { yield 1; } catch (e) { log.push("c" + e); yield 2; } finally { log.push("f"); } } function* g() { try { yield* inner(); } finally { log.push("g"); } } const i = g(); i.next(); const a = i.throw("x"); const b = i.return("r"); return JSON.stringify([a, b, i.next()]) + log.join();"##,
    "[{\"value\":2,\"done\":false},{\"value\":\"r\",\"done\":true},{\"done\":true}]cx,f,g"
);
cases_test!(
    run_settled,
    yield_star_of_an_own_iterator,
    r##"const log = []; const it = { [Symbol.iterator]() { let n = 0; return { next(v) { log.push("n" + v); return { value: n, done: n++ > 1 }; }, return(v) { log.push("r" + v); return { value: "ret", done: true }; } }; } }; function* g() { return yield* it; } const i = g(); const r = [i.next("a"), i.next("b"), i.return("c")]; const j = g(); try { j.next(); j.throw(1); } catch (e) { r.push(e.name); } return JSON.stringify(r) + log.join();"##,
    "[{\"value\":0,\"done\":false},{\"value\":1,\"done\":false},{\"value\":\"ret\",\"done\":true},\"TypeError\"]nundefined,nb,rc,nundefined,rundefined"
);
cases_test!(
    run_settled,
    generator_methods,
    r##"const log = []; class A { constructor() { this.n = 3; } *items() { for (let i = 0; i < this.n; i++) yield i; } *[Symbol.iterator]() { yield* this.items(); } static *s() { yield "s"; } } const o = { *g() { yield this.v; }, v: 4 }; return [...new A()].join() + [...A.s()] + [...o.g()];"##,
    "0,1,2s4"
);
cases_test!(
    run_settled,
    generator_without_brackets,
    r##"const log = []; function* g() { yield; yield
1; const a = yield; return a; } return [...g()].length;"##,
    "3"
);
cases_test!(
    run_settled,
    generator_cannot_be_new,
    r##"const log = []; function* g() {} try { new g(); } catch (e) { return e.name; }"##,
    "TypeError"
);
cases_test!(
    run_settled,
    generator_abandoned_in_a_loop,
    r##"const log = []; function* g() { try { let i = 0; while (true) yield i++; } finally { log.push("cleanup"); } } for (const v of g()) if (v > 2) break; const [a, b] = g(); return log.join() + a + b;"##,
    "cleanup,cleanup01"
);
cases_test!(
    run_settled,
    async_generator,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { async function* g(n) { for (let i = 0; i < n; i++) { await 0; const s = yield tick(i); if (s) log.push(s); } return "end"; } const i = g(2); const r = [await i.next(), await i.next("s"), await i.next(), await i.next()]; for await (const v of g(3)) log.push(v); return JSON.stringify(r) + log.join(); })();"##,
    "[{\"value\":0,\"done\":false},{\"value\":1,\"done\":false},{\"value\":\"end\",\"done\":true},{\"done\":true}]s,0,1,2"
);
cases_test!(
    run_settled,
    async_generator_queue,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { async function* g() { yield 1; await 0; yield 2; } const i = g(); const r = await Promise.all([i.next(), i.next(), i.next(), i.return("x")]); return JSON.stringify(r) + (i[Symbol.asyncIterator]() === i) + Object.prototype.toString.call(i); })();"##,
    "[{\"value\":1,\"done\":false},{\"value\":2,\"done\":false},{\"done\":true},{\"value\":\"x\",\"done\":true}]true[object AsyncGenerator]"
);
cases_test!(
    run_settled,
    async_generator_return_and_throw,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { async function* g() { try { yield 1; yield 2; } catch (e) { yield "c" + e; } finally { await 0; log.push("f"); } } const a = g(); await a.next(); const r = [await a.return(tick("v")), await a.next()]; const b = g(); await b.next(); r.push(await b.throw("t"), await b.next(), await b.next()); return JSON.stringify(r) + log.join(); })();"##,
    "[{\"value\":\"v\",\"done\":true},{\"done\":true},{\"value\":\"ct\",\"done\":false},{\"done\":true},{\"done\":true}]f,f"
);
cases_test!(
    run_settled,
    async_generator_not_started,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { async function* g() { log.push("ran"); yield 1; } const a = g(), b = g(); const r = [await a.return(tick(3)), await a.next()]; try { await b.throw(new Error("e")); } catch (e) { r.push(e.message); } r.push(await b.next()); return JSON.stringify(r) + log.length; })();"##,
    "[{\"value\":3,\"done\":true},{\"done\":true},\"e\",{\"done\":true}]0"
);
cases_test!(
    run_settled,
    async_generator_rejects,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { async function* g() { yield 1; throw new Error("g"); } const i = g(); await i.next(); let m; try { await i.next(); } catch (e) { m = e.message; } return m + JSON.stringify(await i.next()); })();"##,
    "g{\"done\":true}"
);
cases_test!(
    run_settled,
    async_generator_awaits_what_it_yields,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { async function* g() { try { yield fail("y"); } catch (e) { yield "caught " + e.message; } return tick("r"); } const i = g(); return JSON.stringify([await i.next(), await i.next()]); })();"##,
    "[{\"value\":\"caught y\",\"done\":false},{\"value\":\"r\",\"done\":true}]"
);
cases_test!(
    run_settled,
    async_yield_star,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { async function* inner() { const x = yield 1; log.push(x); yield 2; return "r"; } async function* g() { const r = yield* inner(); yield r; yield* [tick(3), 4]; } const i = g(); const out = [(await i.next()).value, (await i.next("s")).value]; for await (const v of i) out.push(v); return out.join() + log.join(); })();"##,
    "1,2,r,3,4s"
);
cases_test!(
    run_settled,
    async_yield_star_return,
    r##"const tick = (v) => Promise.resolve(v); const fail = (m) => Promise.reject(new Error(m)); const log = []; return (async () => { async function* inner() { try { yield 1; } finally { log.push("inner"); } } async function* g() { try { yield* inner(); } finally { log.push("outer"); } } const i = g(); await i.next(); return JSON.stringify(await i.return("x")) + log.join(); })();"##,
    "{\"value\":\"x\",\"done\":true}inner,outer"
);
cases_test!(
    run_settled,
    member_callee_is_read_before_awaited_arguments,
    r##"return (async () => { const o = { f() { return "old"; }, n: 1, list: [] }; const swap = async () => { o.f = () => "new"; return 1; }; const out = [o.f(await swap()), o.f(await swap())]; o.f = function (...a) { return this.n + a.join(); }; const k = { toString() { out.push("key"); return "f"; } }; out.push(o["f"](await 2, 3, ...(await [4, 5])), o[k](await 6)); o.list.push(await 7, await 8); out.push(o.list.length, Math.max(await 9, 1)); let ran = 0; const none = null; try { none.f(await (async () => { ran = 1; })()); } catch (e) { out.push(e.name, ran); } try { o.g(await (async () => { ran = 2; })()); } catch (e) { out.push(e.name, ran); } return out.join("|"); })();"##,
    "old|new|key|12,3,4,5|16|2|9|TypeError|0|TypeError|2"
);
cases_test!(
    run_settled,
    parenthesized_callee_keeps_this_over_an_await,
    r##"return (async () => { const o = { f() { return this === o; } }; const none = null; let r; try { (none?.f)(await 1); } catch (e) { r = e.name; } return [(o.f)(await 1), (o?.f)(await 1), o?.f(await 1), r].join(); })();"##,
    "true,true,true,TypeError"
);
cases_test!(
    run_settled,
    private_method_with_an_awaited_argument,
    r##"class A { #n = 2; #m(x) { return this.#n * x; } async run() { return this.#m(await 21); } } return new A().run();"##,
    "42"
);
cases_test!(
    run_settled,
    nested_async_calls,
    r##"const f = async (n) => n < 200 ? (await f(n + 1)) + 1 : 0; return f(0);"##,
    "200"
);
cases_test!(
    run_settled,
    a_called_member_is_read_once_over_an_await,
    r##"return (async () => { let n = 0; const o = { get f() { n++; return Math.max; } }; const out = [o.f(await 1), n, o["f"](await 2), n, o?.f(await 3), n]; const p = {}; try { out.push(p.f(await (p.f = () => 1))); } catch (e) { out.push(e.name); } return out.join(); })();"##,
    "1,1,2,2,3,3,TypeError"
);
cases_test!(
    run_settled,
    unbounded_async_recursion_rejects,
    r##"const f = async () => { await f(); }; return f().then(() => "none", (e) => e.name);"##,
    "RangeError"
);
cases_test!(
    run_settled,
    a_key_is_converted_once_over_an_await,
    r##"return (async () => { let log = ""; const key = (name) => ({ toString() { log += name[0]; return name; } }); const o = { n: 1, m: null }; const out = [[1, 2, 3][key("indexOf")](await 3), "abc"[key("charAt")](await 1), o[key("n")] += await 4, o[key("m")] ??= await 5]; try { (void 0)[key("x")](await 1); } catch (e) { out.push(e.name); } return out.join() + log; })();"##,
    "2,b,5,5,TypeErroricnnmm"
);
cases_test!(
    run_settled,
    uninitialized_names,
    r##"return (async () => { const r = []; const t = async (f) => { try { r.push(await f()); } catch (e) { r.push(e.name + ": " + e.message); } }; await t(async () => { await 0; return x; let x = 1; }); await t(async () => { const c = await 1; c = 2; }); await t(async () => { for (const v of [await 1, v]) ; }); await t(async () => { { const k = await 3; { await 0; r.push(k); k++; } } }); await t(async (a = 1, { b } = { b: 2 }) => { const d = await a; let e = b; var g = () => d + e + a; await 0; return g(); }); return r.join("|"); })();"##,
    r##"ReferenceError: Cannot access 'x' before initialization|TypeError: Assignment to constant variable.|ReferenceError: Cannot access 'v' before initialization|3|TypeError: Assignment to constant variable.|4"##
);
cases_test!(
    run_settled,
    texts_of_functions,
    r##"const o = { async m() { await 1; }, *g() { yield 1; }, async *h() {} }; class C { static async s() { await 1; } async *t() {} } async function f(a) { await a; } return [o.m, o.g, o.h, C.s, C.prototype.t, f, async (x) => await x, function* () {}].map(String).join("|") + [o.m.name, o.g.name, f.length, f.name].join();"##,
    r##"async m() { await 1; }|*g() { yield 1; }|async *h() {}|async s() { await 1; }|async *t() {}|async function f(a) { await a; }|async (x) => await x|function* () {}m,g,1,f"##
);

extern "C" fn collect_thunk(
    _closure: *const crate::closure::ClosureHeader,
    _this: crate::closure::JsThis,
) -> f64 {
    crate::gc::js_gc_collect();
    bridge::undefined()
}

/// The scope of a suspended call and its kept operands live in the heap: a
/// collection between two resumptions takes none of them.
#[test]
fn suspended_calls_outlive_collections() {
    let text = r##"
        const fresh = (v) => ({ v: [v, "text " + v] });
        const later = (v) => new Promise((r) => r(v)).then((v) => (collect(), fresh(v)));
        async function f(a) {
            const kept = fresh(a);
            const all = [fresh(1).v[1], ...[fresh(2).v[1]], (await later(3)).v[1]];
            try { await later(4).then(() => { throw fresh(5); }); }
            catch (e) { all.push(e.v[1]); }
            finally { await later(6); collect(); all.push(kept.v[1]); }
            return all;
        }
        function* g() { const o = fresh("g"); for (const x of [1, 2]) { const s = yield o.v[1] + x; o.v[1] += s; } }
        async function* h() { for await (const v of [later(7), later(8)]) yield [fresh(v.v[0]), await later(9)]; }
        const i = g(), out = [];
        for (let s, n = 0; !(s = i.next("s" + n++)).done; collect()) out.push(s.value);
        return (async () => {
            out.push(...await f("a"));
            for await (const [a, b] of h()) { collect(); out.push(a.v[1], b.v[1]); }
            return out.join();
        })();
    "##;
    let scope = crate::gc::RuntimeHandleScope::new();
    let info = crate::fn_info!(collect_thunk, 0);
    let collect = crate::closure::js_closure_alloc(info, 0);
    let collect = scope.root_nanbox_f64(crate::value::js_nanbox_pointer(collect as i64));
    let function = dyn_fn(&["collect", text]);
    assert_eq!(
        settled(|| call(function, &[collect.get_nanbox_f64()])),
        "text g1,text gs12,text 1,text 2,text 3,text 5,text a,text 7,text 9,text 8,text 9"
    );
}
