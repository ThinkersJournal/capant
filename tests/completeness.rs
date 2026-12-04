// SPDX-License-Identifier: MIT OR Apache-2.0
//! Error behaviour a stranger depends on (ROADMAP C2-C4).

use capant::*;

fn id() -> CapabilityId {
    CapabilityId::new("kv.get").unwrap()
}

fn row() -> Row {
    Row::capability(id(), "m", "1", State::Yes).evidence(Evidence::probe("p"))
}

fn provider() -> Provider {
    Provider::new("m", vec![Surface::new("m", "1", Config::new())]).unwrap()
}

fn read_back(r: Row) -> Result<Matrix, ParseError> {
    parse(&write(&Matrix::from_rows(vec![r]))).map(|p| p.matrix)
}

#[test]
fn facts_that_cannot_be_written_are_refused_not_changed() {
    // Control: `=` in a value is writable and survives.
    let fine = row().config(Config::new().with("k", "a=b c"));
    assert_eq!(
        read_back(fine.clone()).unwrap(),
        Matrix::from_rows(vec![fine])
    );

    let bad = [
        Config::new().with("k", "x;os=linux"),
        Config::new().with("k", "a\tb"),
        Config::new().with("k", "a\nb"),
        Config::new().with("a=b", "v"),
        Config::new().with("", "v"),
    ];
    for c in bad {
        assert!(read_back(row().config(c.clone())).is_err(), "config {c:?}");
        let ev = Evidence::probe("p").environment(c.clone());
        assert!(read_back(row().evidence(ev)).is_err(), "environment {c:?}");
        let ev = Evidence::probe("p").inherited_from(c.clone());
        assert!(read_back(row().evidence(ev)).is_err(), "inherited {c:?}");
        let mut r = row();
        r.metadata = c.clone();
        assert!(read_back(r).is_err(), "metadata {c:?}");
    }
    assert!(read_back(row().evidence(Evidence::probe("a;b=c"))).is_err());
}

#[test]
fn a_row_that_would_read_as_a_comment_is_refused_not_dropped() {
    let mut r = row();
    r.subject_kind = "#x".into();
    assert!(read_back(r).is_err());
}

#[test]
fn a_future_dated_yes_is_stale_past_the_window() {
    let state = |probed_at| {
        let m = Matrix::from_rows(vec![row().evidence(Evidence::probe("p").at(probed_at))]);
        let mut ctx = Context::new(1_000, Config::new());
        ctx.policy.max_age_secs = Some(10);
        resolve(&m, &provider(), &id(), &ctx, false).state
    };
    // Controls: inside the window, either side of now.
    assert_eq!(state(990), State::Yes);
    assert_eq!(state(1_010), State::Yes);
    assert_eq!(state(1_011), State::Unverified(Why::Stale));
    assert_eq!(state(i64::MAX), State::Unverified(Why::Stale));
}

#[test]
fn a_panicking_probe_is_unverified_and_the_run_goes_on() {
    struct P;
    impl Prober for P {
        fn can_probe(&self, _: &Provider) -> bool {
            true
        }
        fn probe(&self, _: &Provider, cap: &CapabilityId, _: &Context) -> Outcome {
            assert!(cap.as_str() != "kv.get", "boom");
            Outcome::Pass(Evidence::probe("p"))
        }
    }
    let caps = [id(), CapabilityId::new("kv.put").unwrap()];
    let ctx = Context::new(0, Config::new());
    let m = generate(&[provider()], &caps, &P, &Matrix::new(), &ctx);
    assert_eq!(
        m.rows()[0].state,
        State::Unverified(Why::Other("probe panicked".into()))
    );
    assert_eq!(m.rows()[1].state, State::Yes, "control: the next probe ran");
    assert_eq!(parse(&write(&m)).unwrap().matrix, m);
}
