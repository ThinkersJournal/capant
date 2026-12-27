// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README sentence on a row carried over by hand with `Evidence::probe("p").inherited_from(config)`:
//! `resolve` refuses it as `unverified (other environment)` unless `config` holds in the context's
//! environment or `allow_inherited` is true, and then returns `yes` with `inherited` set.

use capant::*;

fn id(s: &str) -> CapabilityId {
    CapabilityId::new(s).unwrap()
}

fn setup(origin: Config) -> (Matrix, Provider, CapabilityId) {
    let row = Row::capability(id("k"), "mem", "1", State::Yes)
        .evidence(Evidence::probe("p").inherited_from(origin));
    let prov = Provider::new("mem", vec![Surface::new("mem", "1", Config::new())]).unwrap();
    (Matrix::from_rows(vec![row]), prov, id("k"))
}

fn ctx() -> Context {
    Context::new(0, Config::new().with("os", "linux").unwrap())
}

#[test]
fn a_foreign_origin_is_refused_unless_allowed() {
    let (m, p, k) = setup(Config::new().with("os", "windows").unwrap());
    let refused = resolve(&m, &p, &k, &ctx(), false);
    assert_eq!(refused.state, State::Unverified(Why::OtherEnvironment));
    assert!(!refused.inherited);
    let allowed = resolve(&m, &p, &k, &ctx(), true);
    assert_eq!(allowed.state, State::Yes);
    assert!(allowed.inherited);
}

#[test]
fn an_origin_that_holds_here_is_accepted_without_consent() {
    let (m, p, k) = setup(Config::new().with("os", "linux").unwrap());
    let r = resolve(&m, &p, &k, &ctx(), false);
    assert_eq!(r.state, State::Yes);
    assert!(r.inherited);
}

#[test]
fn an_origin_that_names_nothing_needs_consent() {
    let (m, p, k) = setup(Config::new());
    let refused = resolve(&m, &p, &k, &ctx(), false);
    assert_eq!(refused.state, State::Unverified(Why::OtherEnvironment));
    let allowed = resolve(&m, &p, &k, &ctx(), true);
    assert_eq!(allowed.state, State::Yes);
    assert!(allowed.inherited);
}

#[test]
fn the_reference_states_when_an_inherited_row_counts() {
    // the three tests above pin the behaviour; this pins the REFERENCE wording to it
    let reference = include_str!("../docs/REFERENCE.md");
    for claim in [
        "Such a row counts when its origin is not empty and every fact in it holds in the context's environment, or when `allow_inherited` is true (an empty origin names no facts, so it always needs `allow_inherited`)",
        "A row that does not count resolves to `unverified (other environment)` with `inherited` false.",
    ] {
        assert!(reference.contains(claim), "REFERENCE lacks: {claim}");
    }
    assert!(!reference.contains("when its origin holds in the context or"));
}

#[test]
fn an_inherited_row_still_goes_stale_loses_to_a_no_row_and_ignores_its_own_environment() {
    // stale: no `probed_at` under a `max_age_secs` window, even though the origin holds here
    let (m, p, k) = setup(Config::new().with("os", "linux").unwrap());
    let windowed = Context {
        policy: Policy {
            max_age_secs: Some(3600),
            ..Policy::default()
        },
        ..ctx()
    };
    let stale = resolve(&m, &p, &k, &windowed, false);
    assert_eq!(stale.state, State::Unverified(Why::Stale));
    assert!(!stale.inherited);
    // a matching `no` row wins over the inherited `yes`
    let no = Row::capability(id("k"), "mem", "1", State::No(Reason::Missing));
    let both = Matrix::from_rows(vec![m.rows()[0].clone(), no]);
    let r = resolve(&both, &p, &k, &ctx(), true);
    assert_eq!(r.state, State::No(Reason::Missing));
    assert!(!r.inherited);
    // the row's own environment is not consulted once an origin is recorded
    let windows = Config::new().with("os", "windows").unwrap();
    let own = Row::capability(id("k"), "mem", "1", State::Yes).evidence(
        Evidence::probe("p")
            .environment(windows)
            .inherited_from(Config::new().with("os", "linux").unwrap()),
    );
    let r = resolve(&Matrix::from_rows(vec![own]), &p, &k, &ctx(), false);
    assert_eq!(r.state, State::Yes);
    assert!(r.inherited);

    let readme = include_str!("../README.md");
    for claim in [
        "for a matching `yes` row, `resolve` returns `yes`",
        "once an origin is recorded the row's own `environment` is not consulted, a matching `no` row for the same provider and capability still wins, and a `max_age_secs` window still turns a row with no `probed_at` into `unverified (stale)`",
    ] {
        assert!(readme.contains(claim), "README lacks: {claim}");
    }
}
