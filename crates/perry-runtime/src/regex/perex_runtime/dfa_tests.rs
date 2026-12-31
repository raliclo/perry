//! The lazy automaton and the evaluator are two exact readings of one
//! program: every search the automaton answers must give the evaluator's match.

use super::*;
use crate::regex::perex_runtime::NearEntry;
use crate::regex::perex_runtime::SearchLimits;
use crate::regex::tests::make_string;
use crate::regex::{RegExpHeader, js_regexp_new};

const WORK: usize = usize::MAX;

/// A RegExp's program, compiled through the production path.
fn regexp(scope: &RuntimeHandleScope, pattern: &str, flags: &str) -> *mut RegExpHeader {
    let pattern = scope.root_string_ptr(make_string(pattern));
    let flags = scope.root_string_ptr(make_string(flags));
    pattern.with_const_ptr(|pattern| flags.with_const_ptr(|flags| js_regexp_new(pattern, flags)))
}

/// The match and every capture span, from the automaton-first search and from
/// the evaluator alone, for one search of `pattern` over `subject` at `start`.
type Answer = Option<Vec<Option<Span>>>;

fn both(
    pattern: &str,
    flags: &str,
    subject: &str,
    start: usize,
    mode: CaptureMode,
) -> (Answer, Answer) {
    let scope = RuntimeHandleScope::new();
    let re = scope.root_raw_mut_ptr(regexp(&scope, pattern, flags));
    let input = scope.root_string_ptr(make_string(subject));
    let mut budget = Budget::new(WORK);
    let memory = MemoryBudget::new(super::super::perex_api::SCRATCH_BYTES);
    let owner = re
        .with_const_ptr::<RegExpHeader, _>(|re| unsafe { GcProgram::from_regexp(&scope, re) })
        .unwrap();
    let program = super::super::perex_api::bind_program(owner, &mut budget).unwrap();
    let subject = super::super::perex_api::bind_heap_subject(input).unwrap();
    let registers = program.with_view(|p| p.register_count()).unwrap();
    let read = |found: Option<Span>, captures: Option<Captures<'_>>| {
        found.map(|full| match captures {
            Some(captures) => captures.to_vec(),
            None => vec![Some(full)],
        })
    };
    let (found, _) = find_near(
        &program,
        &subject,
        start,
        None,
        mode,
        SearchLimits {
            budget: &mut budget,
            memory: &memory,
            quantum: 64,
        },
        &mut poll,
    )
    .unwrap();
    let first = match found {
        Some(m) => read(Some(m.full), m.captures),
        None => None,
    };
    let mut captures = None;
    let (found, _) = evaluate(
        &BoundResources {
            program: &program,
            subject: &subject,
        },
        &(),
        NearEntry {
            registers,
            start,
            near: None,
        },
        mode,
        SearchLimits {
            budget: &mut budget,
            memory: &memory,
            quantum: 64,
        },
        &mut captures,
        &mut poll,
    )
    .unwrap();
    (first, read(found, captures))
}

const CASES: &[(&str, &str, &str)] = &[
    ("[\\0 ]", "g", "0000644\0 "),
    ("[\\0 ]", "g", "12345670"),
    ("\\s+", "", "sha512-abc  sha1-def"),
    ("(foo|bar|baz)=(\\d+)", "", "a=1&baz=42&foo=7"),
    ("\\w+", "g", "  foo bar"),
    ("a*?", "", "aaa"),
    ("(?:)", "", "abc"),
    ("x*", "g", "axxb"),
    ("\\bfo", "", "afo fo"),
    ("\\Bo", "", "o foo"),
    ("^b", "m", "a\nb\nb"),
    ("b$", "m", "ab\nb"),
    ("[a-z]+_[0-9]+", "", "--record_12345--"),
    ("%[0-9a-f]{2}", "gi", "a%2Fb%2fc%zz"),
    ("\\.([^.[]+)", "g", "a.b[c].d"),
    ("é+", "u", "café éé"),
    (".", "u", "😀x"),
    (".", "", "😀x"),
    ("\\u{1F600}", "u", "a😀b😀"),
    ("[^a]", "u", "a😀"),
    ("k", "iu", "\u{212A}k"),
    ("(a)|b", "", "cb"),
    ("a{2,3}", "", "aaaaa"),
    ("(?:ab|a)(?:c|bcd)", "", "xabcd"),
    ("q", "", "no match here"),
    ("a", "y", "ba"),
];

/// Every case, at every start, in both modes: the automaton-first search
/// gives the evaluator's match and captures, and the automaton really
/// answered a share of them (an ineligible-only run would prove nothing).
#[test]
fn dfa_first_search_matches_the_evaluator() {
    let _lock = crate::gc::global_side_table_test_lock();
    let before = DFA_ANSWERS.with(std::cell::Cell::get);
    let mut searches = 0;
    for &(pattern, flags, subject) in CASES {
        let units = subject.encode_utf16().count();
        for start in 0..=units {
            for mode in [CaptureMode::Full, CaptureMode::All] {
                let (first, reference) = both(pattern, flags, subject, start, mode);
                assert_eq!(
                    first, reference,
                    "/{pattern}/{flags} on {subject:?} from {start}"
                );
                searches += 1;
            }
        }
    }
    let answered = DFA_ANSWERS.with(std::cell::Cell::get) - before;
    assert!(
        answered * 2 > searches,
        "the automaton answered {answered} of {searches} searches"
    );
}

/// One bound program searched over `subjects` from their start: the answers,
/// and its automaton storage's length after each search (`None`: it can carry
/// none).
fn searched(
    pattern: &str,
    flags: &str,
    subjects: &[&str],
    mode: CaptureMode,
) -> Vec<(Answer, Option<usize>)> {
    let scope = RuntimeHandleScope::new();
    let re = scope.root_raw_mut_ptr(regexp(&scope, pattern, flags));
    let mut budget = Budget::new(WORK);
    let memory = MemoryBudget::new(super::super::perex_api::SCRATCH_BYTES);
    let owner = re
        .with_const_ptr::<RegExpHeader, _>(|re| unsafe { GcProgram::from_regexp(&scope, re) })
        .unwrap();
    let program = super::super::perex_api::bind_program(owner, &mut budget).unwrap();
    subjects
        .iter()
        .map(|line| {
            let input = scope.root_string_ptr(make_string(line));
            let subject = super::super::perex_api::bind_heap_subject(input).unwrap();
            let (found, _) = find_near(
                &program,
                &subject,
                0,
                None,
                mode,
                SearchLimits {
                    budget: &mut budget,
                    memory: &memory,
                    quantum: 64,
                },
                &mut poll,
            )
            .unwrap();
            let answer = found.map(|m| match m.captures {
                Some(captures) => captures.to_vec(),
                None => vec![Some(m.full)],
            });
            let words = program
                .with_view(|p| {
                    unsafe { super::super::perex_owner::cell_dfa_cache(p) }.map(|c| c.len())
                })
                .unwrap();
            (answer, words)
        })
        .collect()
}

/// A program the automaton cannot read carries no storage. One it can carries
/// none until a search needs automaton states, then the size Perex gives it.
#[test]
fn only_eligible_programs_carry_a_cache() {
    let _lock = crate::gc::global_side_table_test_lock();
    for (pattern, eligible) in [
        ("a+b", true),
        ("(a)\\1", false),
        ("a(?=b)", false),
        ("(?<=a)b", false),
    ] {
        let scope = RuntimeHandleScope::new();
        let re = scope.root_raw_mut_ptr(regexp(&scope, pattern, ""));
        let owner = re
            .with_const_ptr::<RegExpHeader, _>(|re| unsafe { GcProgram::from_regexp(&scope, re) })
            .unwrap();
        let program = super::super::perex_api::bind_program(owner, &mut Budget::new(WORK)).unwrap();
        let initial = program.with_view(dfa::initial_words).unwrap();
        assert_eq!(initial.is_some(), eligible, "/{pattern}/");
        let runs = searched(pattern, "", &["zzz", "xaab", "ab"], CaptureMode::Full);
        for (_, words) in &runs {
            assert_eq!(words.is_some(), eligible, "/{pattern}/");
        }
        if eligible {
            // `z` begins no match: decided before any state, no storage.
            assert_eq!(runs[0], (None, Some(0)), "/{pattern}/");
            let words = runs[1].1.unwrap();
            assert_eq!(words, (initial.unwrap() + 1) & !1, "/{pattern}/");
            assert_eq!(runs[2].1, Some(words), "/{pattern}/");
        }
    }
}

#[test]
fn dfa_decisions_do_not_acquire_evaluator_metadata() {
    let _lock = crate::gc::global_side_table_test_lock();
    let before = EVALUATOR_METADATA_READS.with(std::cell::Cell::get);
    let answered = DFA_ANSWERS.with(std::cell::Cell::get);
    for subject in ["abcdefgh", "abc+def"] {
        let (automaton, evaluator) = both("\\+", "g", subject, 0, CaptureMode::Full);
        assert_eq!(automaton, evaluator);
    }
    assert!(DFA_ANSWERS.with(std::cell::Cell::get) > answered);
    assert_eq!(EVALUATOR_METADATA_READS.with(std::cell::Cell::get), before);
    let (automaton, evaluator) = both("a(?=b)", "", "ab", 0, CaptureMode::Full);
    assert_eq!(automaton, evaluator);
    assert!(EVALUATOR_METADATA_READS.with(std::cell::Cell::get) > before);
}

/// Prefix programs are answered with no automaton storage or evaluator setup.
#[test]
fn literal_prefixes_need_neither_dfa_cache_nor_evaluator_scratch() {
    let _lock = crate::gc::global_side_table_test_lock();
    let prefix_before = LITERAL_PREFIX_ANSWERS.with(std::cell::Cell::get);
    let dfa_before = DFA_ANSWERS.with(std::cell::Cell::get);
    let metadata_before = EVALUATOR_METADATA_READS.with(std::cell::Cell::get);
    for (pattern, flags, subject) in [
        ("^--", "", "--option"),
        ("^--", "g", "x--option"),
        ("^no-", "y", "no-color"),
        ("^é", "u", "éclair"),
        ("^😀", "gu", "😀tail"),
    ] {
        let scope = RuntimeHandleScope::new();
        let re = scope.root_raw_mut_ptr(regexp(&scope, pattern, flags));
        let owner = re
            .with_const_ptr::<RegExpHeader, _>(|re| unsafe { GcProgram::from_regexp(&scope, re) })
            .unwrap();
        let program = super::super::perex_api::bind_program(owner, &mut Budget::new(WORK)).unwrap();
        program
            .with_view(|p| {
                assert!(p.literal_prefix().is_some());
                assert_eq!(dfa::minimum_words(p), Some(0));
                assert!(unsafe { super::super::perex_owner::cell_dfa_cache(p) }.is_none());
            })
            .unwrap();
        for start in 0..=subject.encode_utf16().count() + 1 {
            for mode in [CaptureMode::Full, CaptureMode::All] {
                let (prefix, evaluator) = both(pattern, flags, subject, start, mode);
                assert_eq!(
                    prefix, evaluator,
                    "/{pattern}/{flags} {subject:?} start={start}"
                );
            }
        }
    }
    assert!(LITERAL_PREFIX_ANSWERS.with(std::cell::Cell::get) > prefix_before);
    assert_eq!(DFA_ANSWERS.with(std::cell::Cell::get), dfa_before);
    assert_eq!(
        EVALUATOR_METADATA_READS.with(std::cell::Cell::get),
        metadata_before
    );
}

const CAPTURE_CASES: &[(&str, &str, &str)] = &[
    ("(\\d+)-(\\d+)", "", "a 12-34 b"),
    ("(a)(b)", "y", "ab"),
    ("(b)", "y", "ab"),
    ("^(\\w+) (\\w+)$", "", "foo bar"),
    ("(?:(a)|b)+", "", "abab"),
    ("(a)?b", "", "b"),
    ("^(\\d{4})-(\\d{2})-(\\d{2})$", "", "2024-10-28"),
    ("(\\w+)@(\\w+)\\.com", "", "mail bob@example.com now"),
    ("(a*)(a*)b", "", "aaab"),
    ("(a|ab)(c|bcd)(d*)", "", "xabcd"),
    ("(x)*y", "", "xxxy"),
];

/// Searches whose groups the automaton's capture pass reads agree with the
/// evaluator's, from every start; a one-pass program is answered by the pass
/// and an ambiguous one is declined to the evaluator.
#[test]
fn dfa_capture_pass_matches_the_evaluator() {
    let _lock = crate::gc::global_side_table_test_lock();
    for &(pattern, flags, subject) in CAPTURE_CASES {
        let before = DFA_CAPTURE_ANSWERS.with(std::cell::Cell::get);
        for start in 0..=subject.encode_utf16().count() {
            let (first, reference) = both(pattern, flags, subject, start, CaptureMode::All);
            assert_eq!(
                first, reference,
                "/{pattern}/{flags} on {subject:?} from {start}"
            );
        }
        let answered = DFA_CAPTURE_ANSWERS.with(std::cell::Cell::get) - before;
        let ambiguous = matches!(pattern, "(a*)(a*)b" | "(a|ab)(c|bcd)(d*)");
        if ambiguous {
            assert!(
                answered < subject.encode_utf16().count() + 1,
                "/{pattern}/ is not one-pass"
            );
        } else {
            assert!(answered > 0, "/{pattern}/ is one-pass but never answered");
        }
    }
}

/// The log-line program over many subjects: its first storage, the size
/// Perex gives it, holds the automaton, so it never grows, and the capture
/// pass answers every search.
#[test]
fn dfa_first_storage_holds_a_one_pass_program() {
    let _lock = crate::gc::global_side_table_test_lock();
    let pattern = "^(\\d{4})-(\\d{2})-(\\d{2})T[\\d:]+ \\[(\\w+)\\] user=(\\d+) action=(\\w+) latency=(\\d+)ms$";
    let lines: Vec<String> = (0..120)
        .map(|k| {
            format!(
                "20{:02}-{:02}-{:02}T{:02}:{:02}:{:02} [{}] user={} action={} latency={}ms",
                10 + k % 15,
                1 + k % 12,
                1 + k % 28,
                k % 24,
                k % 60,
                (k * 7) % 60,
                ["info", "warn", "error", "debug"][k % 4],
                k * 31,
                ["login", "logout", "view", "buy_item"][k % 4],
                k * 3
            )
        })
        .collect();
    let subjects: Vec<&str> = lines.iter().map(String::as_str).collect();
    let before = DFA_CAPTURE_ANSWERS.with(std::cell::Cell::get);
    let runs = searched(pattern, "", &subjects, CaptureMode::All);
    let answered = DFA_CAPTURE_ANSWERS.with(std::cell::Cell::get) - before;
    assert_eq!(
        answered,
        lines.len(),
        "the pass answered {answered} searches"
    );
    for (n, (got, _)) in runs.iter().enumerate() {
        let (_, reference) = both(pattern, "", &lines[n], 0, CaptureMode::All);
        assert_eq!(*got, reference, "line {n}");
    }
    let first = runs[0].1.unwrap();
    assert!(first > 0);
    assert!(
        runs.iter().all(|(_, words)| *words == Some(first)),
        "storage grew"
    );
}

/// A program with more states than its first storage holds thrashes, is
/// reallocated at the size Perex reports, and every answer stays exact.
#[test]
fn dfa_storage_grows_for_a_program_that_thrashes() {
    let _lock = crate::gc::global_side_table_test_lock();
    let pattern = "a[ab]{8}c";
    let mut x: u64 = 0x2545_f491_4f6c_dd1d;
    let lines: Vec<String> = (0..12)
        .map(|_| {
            (0..3000)
                .map(|_| {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    ['a', 'b', 'c'][(x % 3) as usize]
                })
                .collect()
        })
        .collect();
    let subjects: Vec<&str> = lines.iter().map(String::as_str).collect();
    let runs = searched(pattern, "", &subjects, CaptureMode::Full);
    for (n, (got, _)) in runs.iter().enumerate() {
        let (_, reference) = both(pattern, "", &lines[n], 0, CaptureMode::Full);
        assert_eq!(*got, reference, "line {n}");
    }
    let first = runs[0].1.unwrap();
    let last = runs.last().unwrap().1.unwrap();
    assert!(last > first, "storage never grew: {first} words");
}

/// A program whose capture pass found two paths alive is not asked again:
/// every later search runs the evaluator from the automaton's span, exactly.
#[test]
fn a_declined_capture_pass_is_not_repeated() {
    let _lock = crate::gc::global_side_table_test_lock();
    let pattern = "(a|ab)(c|bcd)(d*)";
    let subjects = ["xxxabcd and more", "qqq abcd", "zz abcdd tail", "no", "ac"];
    let many: Vec<&str> = subjects.iter().cycle().take(40).copied().collect();
    let before = DFA_CAPTURE_PASSES.with(std::cell::Cell::get);
    let runs = searched(pattern, "", &many, CaptureMode::All);
    let passes = DFA_CAPTURE_PASSES.with(std::cell::Cell::get) - before;
    for (n, (got, _)) in runs.iter().enumerate() {
        let (_, reference) = both(pattern, "", many[n], 0, CaptureMode::All);
        assert_eq!(*got, reference, "search {n}");
    }
    assert_eq!(passes, 1, "{passes} capture passes");
    // The same for a sticky program, which the pass would answer at the start.
    let before = DFA_CAPTURE_PASSES.with(std::cell::Cell::get);
    let runs = searched(
        pattern,
        "y",
        &["abcd", "abcdd", "ac", "abcd"],
        CaptureMode::All,
    );
    let passes = DFA_CAPTURE_PASSES.with(std::cell::Cell::get) - before;
    for (n, (got, _)) in runs.iter().enumerate() {
        let (_, reference) = both(
            pattern,
            "y",
            ["abcd", "abcdd", "ac", "abcd"][n],
            0,
            CaptureMode::All,
        );
        assert_eq!(*got, reference, "sticky search {n}");
    }
    assert_eq!(passes, 1, "{passes} sticky capture passes");
}

/// A match that begins at the search's start is read by one capture pass; a
/// program whose matches keep beginning later is no longer tried there, and
/// one that begins there again takes that back. Every answer is the
/// evaluator's.
#[test]
fn a_match_at_the_searchs_start_is_read_by_one_pass() {
    let _lock = crate::gc::global_side_table_test_lock();
    let pattern = "(\\d+)-(\\d+)(x)?";
    let passes_of = |subjects: &[&str]| {
        let before = DFA_CAPTURE_PASSES.with(std::cell::Cell::get);
        let found = DFA_ANSWERS.with(std::cell::Cell::get);
        let runs = searched(pattern, "", subjects, CaptureMode::All);
        let passes = DFA_CAPTURE_PASSES.with(std::cell::Cell::get) - before;
        let found = DFA_ANSWERS.with(std::cell::Cell::get) - found;
        for (n, (got, _)) in runs.iter().enumerate() {
            let (_, reference) = both(pattern, "", subjects[n], 0, CaptureMode::All);
            assert_eq!(*got, reference, "{:?}", subjects[n]);
        }
        (passes, found)
    };
    // Warm the storage; `both` searches the same shared program once each.
    passes_of(&["1-2"; 4]);
    assert_eq!(passes_of(&["10-20 tail", "1-2x", "7-8"]), (3, 0));
    // The first character rules a start out: only the ordinary two passes.
    assert_eq!(passes_of(&["a 1-2", "b 3-4x"]).0, 2);
    // Starts that fail later are given up after a few.
    passes_of(&["1-2"; 4]);
    let late = ["5 1-2"; 12];
    let (passes, found) = passes_of(&late);
    assert_eq!(found, 12);
    assert_eq!(passes, 14);
    assert_eq!(passes_of(&["5 1-2"]).0, 1);
    // A program that never matched at a start is not tried at one, so what a
    // failed try could meet there does not count against it.
    let program = "(?:(q)|(q)x|(7))-(\\d)";
    let before = DFA_CAPTURE_ANSWERS.with(std::cell::Cell::get);
    let runs = searched(program, "", &["q 7-1", "q 7-2", "q 7-3"], CaptureMode::All);
    assert!(runs.iter().all(|(got, _)| got.is_some()));
    assert_eq!(DFA_CAPTURE_ANSWERS.with(std::cell::Cell::get) - before, 3);
    // A match at the start is found by the ordinary search first, then tried.
    passes_of(&["1-2"; 3]);
    assert_eq!(passes_of(&["1-2", "3-4"]), (2, 0));
}

/// The same comparison over generated programs and subjects, from every start,
/// with one program's storage kept across its searches.
#[test]
fn generated_searches_agree_with_the_evaluator() {
    let _lock = crate::gc::global_side_table_test_lock();
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut pick = |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n as u64) as usize
    };
    let atoms = [
        "a",
        "b",
        "-",
        "\\d",
        "[ab]",
        "(a)",
        "(b|-)",
        "(\\d+)",
        "(a*)",
        "(?:(a)|b)",
        ".",
        "\\b",
        "(?:a(b)?)",
        "(\\w)",
        "$",
        "^",
    ];
    let counts = ["", "", "", "?", "*", "+", "??", "*?", "{2}"];
    for _ in 0..400 {
        let mut pattern = String::new();
        for _ in 0..1 + pick(5) {
            let atom = atoms[pick(atoms.len())];
            pattern.push_str(atom);
            if !matches!(atom, "\\b" | "$" | "^") {
                pattern.push_str(counts[pick(counts.len())]);
            }
        }
        let flags = ["", "", "i", "m", "y", "u", "s"][pick(7)];
        for _ in 0..4 {
            let subject: String = (0..pick(14))
                .map(|_| ["a", "b", "-", "1", "2", " ", "\n", "A", "é"][pick(9)])
                .collect();
            for start in 0..=subject.encode_utf16().count() {
                let (first, reference) = both(&pattern, flags, &subject, start, CaptureMode::All);
                assert_eq!(
                    first, reference,
                    "/{pattern}/{flags} on {subject:?} from {start}"
                );
            }
        }
    }
}
