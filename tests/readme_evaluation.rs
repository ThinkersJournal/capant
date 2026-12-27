// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README names the type `evaluate` returns and what its iterators yield (ROADMAP C117).

use capant::*;

fn id(s: &str) -> CapabilityId {
    CapabilityId::new(s).unwrap()
}

#[test]
fn evaluate_returns_the_named_type_and_the_readme_says_so() {
    let provider = Provider::new("a", vec![Surface::new("a", "1", Config::new())]).unwrap();
    let matrix = Matrix::from_rows(vec![
        Row::capability(id("kv.get"), "a", "1", State::Yes).evidence(Evidence::probe("p")),
    ]);
    let need = Need::new(vec![id("kv.get")]);
    let ctx = Context::new(0, Config::new());
    // The signature the README states, written as types.
    let result: Result<Evaluation, DuplicateProvider> = evaluate(&[provider], &need, &matrix, &ctx);
    let eval = result.unwrap();
    let satisfying: Vec<&Entry> = eval.satisfying().collect();
    let rejected: Vec<&Entry> = eval.rejected().collect();
    assert_eq!((satisfying.len(), rejected.len()), (1, 0));

    let readme = include_str!("../README.md");
    for claim in [
        "`evaluate` returns `Result<Evaluation, DuplicateProvider>`",
        "`satisfying()` and `rejected()` yield `&Entry`",
    ] {
        assert!(readme.contains(claim), "README lacks: {claim}");
    }
    // Control: a claim naming another type is not in the README.
    assert!(!readme.contains("`evaluate` returns `Result<Report,"));
}
