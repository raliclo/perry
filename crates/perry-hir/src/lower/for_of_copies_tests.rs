//! A for-of whose body suspends and holds a loop or a `try` is lowered once;
//! any other admitted body keeps its counted walk beside the general loop.

#![cfg(test)]

use perry_diagnostics::SourceCache;

/// How many copies of the call `mark()` the lowered program holds.
fn copies(src: &str) -> usize {
    let src = src.to_string();
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(move || {
            let mut cache = SourceCache::new();
            let parsed = perry_parser::parse_typescript_with_cache(&src, "copies.ts", &mut cache)
                .expect("parse should succeed");
            let module = crate::lower_module(&parsed.module, "test", "copies.ts")
                .expect("lower should succeed");
            format!("{module:?}")
                .matches("String(\"the mark\")")
                .count()
        })
        .expect("spawn lower thread")
        .join()
        .expect("lower thread panicked")
}

const MARK: &str = "console.log('the mark');";

#[test]
fn nested_loops_around_a_for_await_do_not_multiply() {
    for source in ["xs", "[0, 2]"] {
        let mut body = format!("for await (const c of s) {{ {MARK} }}");
        let once = copies(&format!("async function f(xs: any, s: any) {{ {body} }}"));
        assert!(once > 0);
        for _ in 0..4 {
            body = format!("for (const v of {source}) {{ {body} }}");
            assert_eq!(
                copies(&format!("async function f(xs: any, s: any) {{ {body} }}")),
                once
            );
            assert_eq!(copies(&format!("let xs: any, s: any; {body}")), once);
        }
    }
}

#[test]
fn a_body_that_awaits_inside_a_try_is_lowered_once() {
    let program = |body: &str| {
        copies(&format!(
            "async function f(xs: any, p: any) {{ for (const v of xs) {{ {body} }} }}"
        ))
    };
    assert_eq!(program(&format!("try {{ await p; {MARK} }} catch {{}}")), 1);
    assert_eq!(program(&format!("await using r = p; {MARK}")), 1);
    // One copy per arm: the body has no loop or `try`, or does not suspend.
    assert_eq!(program(&format!("await p; {MARK}")), 2);
    assert_eq!(program(&format!("try {{ {MARK} }} catch {{}}")), 2);
    // The `await` is the arrow's own.
    let arrow = format!("const g = async () => {{ await p; }}; try {{ {MARK} }} catch {{}}");
    assert_eq!(program(&arrow), 2);
}
