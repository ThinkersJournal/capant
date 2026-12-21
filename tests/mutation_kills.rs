// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests that pin behaviour a mutation run (cargo-mutants, 0.1.22) showed nothing asserted:
//! every error's message text, and what `generate` carries over from a committed matrix.

use capant::*;

fn id(s: &str) -> CapabilityId {
    CapabilityId::new(s).unwrap()
}

#[test]
fn error_messages_say_what_went_wrong() {
    assert_eq!(
        Config::parse("nokey").unwrap_err().to_string(),
        "config piece \"nokey\" is not key=value"
    );
    assert_eq!(
        Config::parse("a=1;a=2").unwrap_err().to_string(),
        "config key \"a\" appears twice"
    );
    assert_eq!(
        Provider::new("p", vec![]).unwrap_err().to_string(),
        "provider `p` has no surface"
    );
    let s = || Surface::new("b", "1", Config::new());
    let dup = [
        Provider::new("p", vec![s()]).unwrap(),
        Provider::new("p", vec![s()]).unwrap(),
    ];
    let err = evaluate(
        &dup,
        &Need::new(vec![id("x")]),
        &Matrix::new(),
        &Context::default(),
    )
    .unwrap_err();
    assert_eq!(err.to_string(), "two providers are named `p`");
    assert_eq!(
        CapabilityId::new("").unwrap_err().to_string(),
        "capability id is empty"
    );
    assert!(
        CapabilityId::new("A")
            .unwrap_err()
            .to_string()
            .contains("byte 0")
    );
    assert!(
        CapabilityId::new("a..b")
            .unwrap_err()
            .to_string()
            .contains("doubled '.'")
    );
    assert!(
        parse("").err().unwrap().to_string().contains("no header"),
        "ParseError text"
    );
}

struct Only(&'static str);

impl Prober for Only {
    fn can_probe(&self, p: &Provider) -> bool {
        p.id() == self.0
    }
    fn probe(&self, _: &Provider, cap: &CapabilityId, _: &Context) -> Outcome {
        Outcome::Pass(Evidence::probe(cap.as_str()))
    }
}

fn provider() -> Provider {
    Provider::new("acct", vec![Surface::new("acct", "1", Config::new())]).unwrap()
}

fn caps() -> Vec<CapabilityId> {
    vec![id("a"), id("b")]
}

fn yes(cap: &str) -> Row {
    Row::capability(id(cap), "acct", "1", State::Yes).evidence(Evidence::probe("p").at(5))
}

fn regen(committed: Vec<Row>) -> Matrix {
    let ctx = Context::new(900, Config::new().with("os", "linux").unwrap());
    generate(
        &[provider()],
        &caps(),
        &Only("nothing"),
        &Matrix::from_rows(committed),
        &ctx,
    )
}

fn carried(m: &Matrix) -> bool {
    m.rows().iter().any(|r| r.state == State::Yes)
}

#[test]
fn carry_over_needs_each_wanted_capability_exactly_once() {
    assert!(
        carried(&regen(vec![yes("a"), yes("b")])),
        "control: complete"
    );
    // Same row count as the wanted list, but `a` twice and `b` missing.
    assert!(
        !carried(&regen(vec![yes("a"), yes("a")])),
        "duplicate, one missing"
    );
    // Every wanted capability once, plus one extra row for the same surface.
    assert!(
        !carried(&regen(vec![yes("a"), yes("b"), yes("c")])),
        "an extra row is not a match"
    );
}

#[test]
fn carry_over_marks_only_yes_rows_and_keeps_an_existing_origin() {
    let old = Config::new().with("os", "windows").unwrap();
    let kept = yes("a").evidence(Evidence::probe("p").at(5).inherited_from(old.clone()));
    let no = Row::capability(id("b"), "acct", "1", State::No(Reason::Wrong));
    let m = regen(vec![kept, no]);
    let get = |c: &str| m.rows().iter().find(|r| r.subject.as_str() == c).unwrap();
    assert_eq!(
        get("a").evidence.inherited_from,
        Some(old),
        "an origin already recorded is not overwritten"
    );
    assert_eq!(
        get("b").evidence.inherited_from,
        None,
        "a non-yes row gets no mark"
    );
    // Control: a yes row with no origin is marked with its own environment.
    let m2 = regen(vec![yes("a"), yes("b")]);
    assert!(
        m2.rows()
            .iter()
            .all(|r| r.evidence.inherited_from.is_some())
    );
}
