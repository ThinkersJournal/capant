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
    let fine = row().config(Config::new().with("k", "a=b c").unwrap());
    assert_eq!(
        read_back(fine.clone()).unwrap(),
        Matrix::from_rows(vec![fine])
    );

    // A config that could not be written cannot be built: `with` refuses each of these.
    for (k, v) in [
        ("k", "x;os=linux"),
        ("k", "a\tb"),
        ("k", "a\nb"),
        ("a=b", "v"),
        ("", "v"),
    ] {
        assert!(Config::new().with(k, v).is_err(), "{k:?}={v:?}");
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
    // The README says the file encodes the panic as a `no` row with this reason, and that `check`
    // of it against a fresh run that panicked the same way is ok. Control: the next row is a `yes`.
    let text = write(&m);
    assert!(text.contains("UNVERIFIED: probe panicked"));
    assert_eq!(text.matches("UNVERIFIED: probe panicked").count(), 1);
    let fresh = generate(&[provider()], &caps, &P, &Matrix::new(), &ctx);
    assert!(check(&text, &fresh, &ctx).is_ok());
}

#[test]
fn check_ignores_rows_of_other_kinds_the_run_did_not_make() {
    let generated = Matrix::from_rows(vec![row()]);
    let mut measured = row();
    measured.subject_kind = "measurement".into();
    let committed = write(&Matrix::from_rows(vec![row(), measured.clone()]));
    let ctx = Context::new(0, Config::new());
    assert!(check(&committed, &generated, &ctx).is_ok());
    // Controls: a stray capability row still fails, and so does a measurement the run disagrees with.
    let mut stray = row();
    stray.backend = "other".into();
    let tampered = write(&Matrix::from_rows(vec![row(), stray]));
    assert!(!check(&tampered, &generated, &ctx).is_ok());
    let mut other = measured.clone();
    other.note = "changed".into();
    let with_own = Matrix::from_rows(vec![row(), other]);
    assert!(!check(&committed, &with_own, &ctx).is_ok());
}

#[test]
fn rows_age_only_when_a_window_is_set_and_now_zero_does_not_stop_it() {
    // The README once said `Context::new(0, ..)` means rows never age. Known-bad first: with a
    // window, `now = 0` against a row probed at 1_000 is stale (it is dated ahead of the window).
    let m = Matrix::from_rows(vec![row().evidence(Evidence::probe("p").at(1_000))]);
    let state = |now: i64, window: Option<i64>| {
        let mut ctx = Context::new(now, Config::new());
        ctx.policy.max_age_secs = window;
        resolve(&m, &provider(), &id(), &ctx, false).state
    };
    assert_eq!(state(0, Some(10)), State::Unverified(Why::Stale));
    // Controls: no window never ages, whatever `now` is; a window ages a row only past it.
    assert_eq!(state(0, None), State::Yes);
    assert_eq!(state(i64::MAX / 2, None), State::Yes);
    assert_eq!(state(1_005, Some(10)), State::Yes);
    assert_eq!(state(5_000, Some(10)), State::Unverified(Why::Stale));
}

#[test]
fn a_panic_on_one_side_of_check_is_a_difference_not_a_pass() {
    // The README says a file from a panicking run checks ok against a fresh run that panicked the
    // same way. This is the other case: the panic happens on one side only.
    struct P(bool);
    impl Prober for P {
        fn can_probe(&self, _: &Provider) -> bool {
            true
        }
        fn probe(&self, _: &Provider, _: &CapabilityId, _: &Context) -> Outcome {
            assert!(!self.0, "boom");
            Outcome::Pass(Evidence::probe("p"))
        }
    }
    let caps = [id()];
    let ctx = Context::new(0, Config::new());
    let run = |panics| generate(&[provider()], &caps, &P(panics), &Matrix::new(), &ctx);
    let (panicked, fine) = (run(true), run(false));
    // Controls: the same side on both sides is ok, whichever side it is.
    assert!(check(&write(&panicked), &panicked, &ctx).is_ok());
    assert!(check(&write(&fine), &fine, &ctx).is_ok());
    // A committed panic against a fresh pass, and the reverse, are both failures that name the row.
    for (committed, fresh) in [(&panicked, &fine), (&fine, &panicked)] {
        let report = check(&write(committed), fresh, &ctx);
        assert!(!report.is_ok());
        assert_eq!(report.missing.len(), 1, "{report}");
        assert_eq!(report.unexpected.len(), 1, "{report}");
    }
}
