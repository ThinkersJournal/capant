// SPDX-License-Identifier: MIT OR Apache-2.0
//! README clauses that `docs/README-CLAIMS-VS-TESTS.md` listed as untested, each with a test and
//! a control.

use capant::*;

fn id(s: &str) -> CapabilityId {
    CapabilityId::new(s).unwrap()
}

fn row(cap: &str, ev: Evidence) -> Row {
    Row::capability(id(cap), "mem", "1", State::Yes).evidence(ev)
}

fn provider() -> Provider {
    Provider::new("mem", vec![Surface::new("mem", "1", Config::new())]).unwrap()
}

// README: "a small number such as `1_000` is written `1970-01-01T00:16:40Z`".
#[test]
fn one_thousand_seconds_is_written_as_00_16_40() {
    assert_eq!(time::format(1_000), "1970-01-01T00:16:40Z");
    assert_eq!(
        time::format(0),
        "1970-01-01T00:00:00Z",
        "control: the epoch"
    );
    let m = Matrix::from_rows(vec![row("kv.get", Evidence::probe("p").at(1_000))]);
    assert!(write(&m).contains("1970-01-01T00:16:40Z"));
}

// README: "a column such as `probed_at` is present when any row has a value for it, and a row
// without one has an empty cell there"; "`write` adds a column only when some row has a value".
#[test]
fn a_column_is_written_only_when_some_row_has_a_value_and_other_rows_get_an_empty_cell() {
    let none = Matrix::from_rows(vec![row("kv.get", Evidence::probe("p"))]);
    let header = |m: &Matrix| write(m).lines().next().unwrap().to_string();
    assert!(!header(&none).contains("probed_at"), "{}", header(&none));

    let some = Matrix::from_rows(vec![
        row("kv.get", Evidence::probe("p").at(1_000)),
        row("kv.put", Evidence::probe("p")),
    ]);
    let text = write(&some);
    let cols: Vec<&str> = text.lines().next().unwrap().split('\t').collect();
    let at = cols.iter().position(|c| *c == "probed_at").expect("column");
    let lines: Vec<Vec<&str>> = text.lines().map(|l| l.split('\t').collect()).collect();
    assert_eq!(
        lines[1][at], "1970-01-01T00:16:40Z",
        "control: the row with a value"
    );
    assert_eq!(lines[2][at], "", "the row without one has an empty cell");
    // The column is optional: the same text reads back.
    assert_eq!(parse(&text).unwrap().matrix, some);
}

// README: "`rejected()` and `satisfying()` are iterators ... (so `.count()`, not `.len()`)".
#[test]
fn rejected_and_satisfying_are_iterators() {
    let need = Need::new(vec![id("kv.get")]);
    let m = Matrix::from_rows(vec![row("kv.get", Evidence::probe("p"))]);
    let ctx = Context::new(0, Config::new());
    let e = evaluate(&[provider()], &need, &m, &ctx).unwrap();
    assert_eq!(e.satisfying().count(), 1);
    assert_eq!(e.rejected().count(), 0);
    let e2 = evaluate(&[provider()], &need, &Matrix::new(), &ctx).unwrap();
    assert_eq!(
        (e2.satisfying().count(), e2.rejected().count()),
        (0, 1),
        "control"
    );
}

// README: "`Provider` is `Clone`"; the `resolve` result has public fields `state`, `inherited`,
// `evidence` and `elsewhere`.
#[test]
fn provider_is_clone_and_resolved_has_its_public_fields() {
    fn is_clone<T: Clone>() {}
    is_clone::<Provider>();
    let m = Matrix::from_rows(vec![row("kv.get", Evidence::probe("p"))]);
    let r = resolve(
        &m,
        &provider().clone(),
        &id("kv.get"),
        &Context::new(0, Config::new()),
        false,
    );
    assert_eq!(r.state, State::Yes);
    assert!(!r.inherited);
    assert_eq!(
        r.evidence.as_ref().and_then(|e| e.probe.as_deref()),
        Some("p")
    );
    let _ = &r.elsewhere;
}

// README: the error types implement `Display` and `std::error::Error`.
#[test]
fn the_named_error_types_implement_display_and_error() {
    fn both<T: std::error::Error + std::fmt::Display>() {}
    both::<ConfigError>();
    both::<ParseError>();
    both::<IdError>();
    both::<CheckError>();
    both::<DuplicateProvider>();
    both::<Unmet>();
    both::<NoSurface>();
}

// README: a matrix whose rows are all `unverified (not set up)` also passes `check`.
struct Away;
impl Prober for Away {
    fn can_probe(&self, _: &Provider) -> bool {
        false
    }
    fn probe(&self, _: &Provider, _: &CapabilityId, _: &Context) -> Outcome {
        unreachable!("can_probe is false")
    }
}

#[test]
fn an_all_not_set_up_matrix_passes_check() {
    let ctx = Context::new(0, Config::new());
    let caps = [id("kv.get"), id("kv.put")];
    let m = generate(&[provider()], &caps, &Away, &Matrix::new(), &ctx);
    assert!(
        m.rows()
            .iter()
            .all(|r| r.state == State::Unverified(Why::NotSetUp))
    );
    assert!(check(&write(&m), &m, &ctx).is_ok());
    // Control: a file that differs from the fresh run does not pass.
    let other = generate(&[provider()], &[id("kv.get")], &Away, &Matrix::new(), &ctx);
    assert!(!check(&write(&m), &other, &ctx).is_ok());
}

// README: `carried` is inherited rows, listed for review only: never a failure and not printed.
struct Linux;
impl Prober for Linux {
    fn can_probe(&self, p: &Provider) -> bool {
        p.id() == "here"
    }
    fn probe(&self, _: &Provider, cap: &CapabilityId, _: &Context) -> Outcome {
        Outcome::Pass(Evidence::probe(cap.as_str()))
    }
}

#[test]
fn carried_rows_are_listed_but_do_not_fail_or_print() {
    let two = vec![
        Provider::new("here", vec![Surface::new("here", "1", Config::new())]).unwrap(),
        Provider::new("away", vec![Surface::new("away", "1", Config::new())]).unwrap(),
    ];
    let caps = [id("kv.get")];
    let mut win = Context::new(500, Config::new().with("os", "windows").unwrap());
    win.environment = Config::new().with("os", "windows").unwrap();
    struct Both;
    impl Prober for Both {
        fn can_probe(&self, _: &Provider) -> bool {
            true
        }
        fn probe(&self, _: &Provider, c: &CapabilityId, _: &Context) -> Outcome {
            Outcome::Pass(Evidence::probe(c.as_str()))
        }
    }
    let committed = generate(&two, &caps, &Both, &Matrix::new(), &win);
    let lin = Context::new(900, Config::new().with("os", "linux").unwrap());
    let regen = generate(&two, &caps, &Linux, &committed, &lin);
    let report = check(&write(&regen), &regen, &lin);
    assert!(!report.carried.is_empty(), "control: a row was carried");
    assert!(report.is_ok());
    assert_eq!(report.to_string(), "ok");
    assert!(!report.to_string().contains("carried"));
}

// README: the edition and the minimum Rust version; the licence.
#[test]
fn the_readme_edition_rust_version_and_licence_match_cargo_toml() {
    let cargo = include_str!("../Cargo.toml");
    let readme = include_str!("../README.md");
    assert!(cargo.contains("edition = \"2024\""));
    assert!(cargo.contains("rust-version = \"1.88\""));
    assert!(cargo.contains("license = \"MIT OR Apache-2.0\""));
    assert!(
        readme.contains("1.88"),
        "the README names the minimum Rust version"
    );
    assert!(
        readme.contains("MIT OR Apache-2.0"),
        "the README names the licence"
    );
}
