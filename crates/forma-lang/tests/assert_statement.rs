//! `assert lhs <op> rhs [, "message"]` statements in Forma-Pipe.
use forma_core::Scene;
use forma_lang::{eval_script, Dialect, SPEC_PIPE, SPEC_PIPE_GBNF};

fn run(scene: &mut Scene, src: &str) -> Result<(), String> {
    eval_script(scene, Dialect::Pipe, src).map(|_| ())
}

#[test]
fn passing_asserts_change_nothing() {
    let mut s = Scene::new();
    run(
        &mut s,
        "a = box(1, 1, 1)\nb = box(1, 1, 1, at=(2, 0, 0))\n\
         assert clearance(a, b) >= 0.5\nassert section(a, 0) > 0.5\n\
         w = 0.04\nassert w * 2 <= 0.1\nassert 1 < 2\nassert 2 > 1\nassert 3 == 3\nassert 3 != 4",
    )
    .unwrap();
    assert_eq!(s.part_names().len(), 2);
}

#[test]
fn every_operator_fails_when_false() {
    for src in [
        "assert 2 < 1",
        "assert 2 <= 1",
        "assert 1 > 2",
        "assert 1 >= 2",
        "assert 1 == 2",
        "assert 1 != 1",
    ] {
        let err = run(&mut Scene::new(), src).unwrap_err();
        assert!(err.starts_with("line 1: assert failed: "), "{src}: {err}");
    }
}

#[test]
fn failure_reports_expression_values_and_message() {
    let err = run(
        &mut Scene::new(),
        "a = box(1, 1, 1)\nb = box(1, 1, 1, at=(2, 0, 0))\nassert clearance(a, b) >= 1.5, \"gap too small\"",
    )
    .unwrap_err();
    assert_eq!(
        err,
        "line 3: assert failed: gap too small: clearance(a, b) >= 1.5 (left 1, right 1.5)"
    );
}

#[test]
fn failed_assert_rolls_back_the_script() {
    let mut s = Scene::new();
    run(&mut s, "base = box(1, 1, 1)").unwrap();
    let err = run(&mut s, "extra = box(1, 1, 1, at=(3, 0, 0))\nassert clearance(base, extra) > 5");
    assert!(err.is_err());
    assert_eq!(s.part_names(), vec!["base".to_string()]);
}

#[test]
fn malformed_asserts_are_rejected() {
    let cases = [
        ("assert 1", "assert expects a comparison"),
        ("assert 1 = 1", "assert expects a comparison"),
        ("assert 1 < 2, 3", "assert message must be a string"),
        ("assert 1 < 2 3", "unexpected"),
        ("a = box(1, 1, 1)\nassert a > 1", "expected number"),
        ("def assert(x) = x", "cannot redefine built-in 'assert'"),
    ];
    for (src, want) in cases {
        let err = run(&mut Scene::new(), src).unwrap_err();
        assert!(err.contains(want), "{src}: {err}");
    }
}

#[test]
fn comparisons_are_only_allowed_in_assert() {
    assert!(run(&mut Scene::new(), "x = 1 < 2").is_err());
}

#[test]
fn spec_and_grammar_document_assert() {
    assert!(SPEC_PIPE.contains("assert expr"));
    assert!(SPEC_PIPE_GBNF.contains("assert-stmt"));
}
