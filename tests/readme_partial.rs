// SPDX-License-Identifier: MIT OR Apache-2.0
//! The missing assertions of the README clauses that `docs/README-CLAIMS-VS-TESTS.md` listed as
//! partly tested. Each test names the clause it adds to.

use capant::*;
use std::sync::atomic::{AtomicUsize, Ordering};

fn id(s: &str) -> CapabilityId {
    CapabilityId::new(s).unwrap()
}

fn prov(name: &str) -> Provider {
    Provider::new(name, vec![Surface::new(name, "1", Config::new())]).unwrap()
}

fn yes(cap: &str, backend: &str, ev: Evidence) -> Row {
    Row::capability(id(cap), backend, "1", State::Yes).evidence(ev)
}

fn ctx(now: i64) -> Context {
    Context::new(now, Config::new())
}

struct Probes(AtomicUsize, Option<i64>);
impl Prober for Probes {
    fn can_probe(&self, _: &Provider) -> bool {
        true
    }
    fn probe(&self, _: &Provider, cap: &CapabilityId, _: &Context) -> Outcome {
        self.0.fetch_add(1, Ordering::SeqCst);
        let e = Evidence::probe(cap.as_str());
        Outcome::Pass(match self.1 {
            Some(t) => e.at(t),
            None => e,
        })
    }
}

// "`Report` is `Debug`, `Clone`, `PartialEq`; `Resolved` is `Debug`; every field of a `Report`
// prints with `{:?}`".
#[test]
fn report_and_resolved_derives_and_field_debug() {
    fn all<T: std::fmt::Debug + Clone + PartialEq>() {}
    all::<Report>();
    fn dbg_only<T: std::fmt::Debug>() {}
    dbg_only::<Resolved>();
    let r = check("", &Matrix::new(), &ctx(0));
    assert!(r.parse_error.is_some(), "control: the field is populated");
    let _ = (
        format!("{:?}", r.parse_error),
        format!("{:?}", r.warnings),
        format!("{:?}", r.missing),
        format!("{:?}", r.unexpected),
        format!("{:?}", r.reordered),
        format!("{:?}", r.stale),
        format!("{:?}", r.carried),
    );
    assert_eq!(r.clone(), r);
}

// "`with` returns `Err(ConfigError::Unwritable(..))`" for each unwritable case.
#[test]
fn with_refuses_every_listed_unwritable_fact() {
    let bad = [
        ("a", "x;y"),
        ("a", "x\ty"),
        ("a", "x\ny"),
        ("", "x"),
        ("a=b", "x"),
        ("a;b", "x"),
        ("a\tb", "x"),
        ("a\nb", "x"),
    ];
    for (k, v) in bad {
        assert!(
            matches!(Config::new().with(k, v), Err(ConfigError::Unwritable(_))),
            "{k:?}={v:?}"
        );
    }
    assert!(Config::new().with("a", "x").is_ok(), "control");
}

// "`report.stale` ... one line per stale row"; "`stale` is judged separately, from the file's own
// `probed_at`".
#[test]
fn stale_lists_every_old_row_and_reads_the_files_probed_at() {
    let old = Matrix::from_rows(vec![
        yes("kv.get", "mem", Evidence::probe("p").at(0)),
        yes("kv.put", "mem", Evidence::probe("p").at(0)),
    ]);
    let mut c = ctx(100);
    c.policy.max_age_secs = Some(10);
    let r = check(&write(&old), &old, &c);
    assert_eq!(r.stale.len(), 2, "{:?}", r.stale);
    assert!(r.stale.contains(&"kv.get on mem".to_string()));
    assert!(r.stale.contains(&"kv.put on mem".to_string()));
    // The fresh run's own `probed_at` is new, the file's is old: stale comes from the file.
    let fresh = Matrix::from_rows(vec![
        yes("kv.get", "mem", Evidence::probe("p").at(100)),
        yes("kv.put", "mem", Evidence::probe("p").at(100)),
    ]);
    assert_eq!(check(&write(&old), &fresh, &c).stale.len(), 2);
    // Control: a file that is itself recent is not stale against the same fresh run.
    assert!(check(&write(&fresh), &fresh, &c).stale.is_empty());
}

// "outcomes are required first (need order), then preferred"; "`explain()` gives one line per
// outcome".
#[test]
fn outcomes_are_required_then_preferred_and_explain_has_a_line_each() {
    let need = Need::new(vec![id("a"), id("b")]).prefer(vec![id("c")]);
    let m = Matrix::from_rows(vec![yes("a", "p", Evidence::probe("x"))]);
    let e = evaluate(&[prov("p")], &need, &m, &ctx(0)).unwrap();
    let entry = &e.entries()[0];
    let ids: Vec<&str> = entry.outcomes.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(ids, ["a", "b", "c"]);
    assert_eq!(entry.explain().len(), 3);
    let roles: Vec<_> = entry.outcomes.iter().map(|o| o.role).collect();
    assert_eq!(roles[0], roles[1]);
    assert_ne!(roles[1], roles[2]);
}

// "a duplicate is two rows with the same kind, subject, backend, version and config".
#[test]
fn a_duplicate_needs_every_key_part_equal() {
    let warn = |rows: Vec<Row>| {
        parse(&write(&Matrix::from_rows(rows)))
            .unwrap()
            .warnings
            .len()
    };
    let a = yes("kv.get", "mem", Evidence::probe("p"));
    assert_eq!(
        warn(vec![a.clone(), a.clone()]),
        1,
        "control: identical rows"
    );
    let mut v2 = a.clone();
    v2.version = "2".into();
    assert_eq!(warn(vec![a.clone(), v2]), 0, "version differs");
    let c = a
        .clone()
        .config(Config::new().with("mode", "fast").unwrap());
    assert_eq!(warn(vec![a.clone(), c]), 0, "config differs");
    let mut b = a.clone();
    b.backend = "disk".into();
    assert_eq!(warn(vec![a, b]), 0, "backend differs");
}

// "a kept `no` stays a plain `no` and is not inherited" (the state stays `no`).
#[test]
fn a_kept_no_row_keeps_its_state() {
    struct Both;
    impl Prober for Both {
        fn can_probe(&self, _: &Provider) -> bool {
            true
        }
        fn probe(&self, _: &Provider, _: &CapabilityId, _: &Context) -> Outcome {
            Outcome::Fail {
                reason: Reason::Other("broke".into()),
                evidence: Evidence::probe("p"),
            }
        }
    }
    struct HereOnly;
    impl Prober for HereOnly {
        fn can_probe(&self, p: &Provider) -> bool {
            p.id() == "here"
        }
        fn probe(&self, _: &Provider, _: &CapabilityId, _: &Context) -> Outcome {
            unreachable!()
        }
    }
    let two = [prov("here"), prov("away")];
    let caps = [id("kv.get")];
    let committed = generate(&two, &caps, &Both, &Matrix::new(), &ctx(0));
    let regen = generate(&two, &caps, &HereOnly, &committed, &ctx(0));
    let kept = regen.rows().iter().find(|r| r.backend == "away").unwrap();
    assert_eq!(kept.state, State::No(Reason::Other("broke".into())));
    assert_eq!(kept.evidence.inherited_from, None);
}

// "one line per problem, joined by a newline, no trailing one".
#[test]
fn a_report_has_no_trailing_newline() {
    let row = |b: &str| yes("kv.get", b, Evidence::probe("p"));
    let a = Matrix::from_rows(vec![row("a")]);
    let b = Matrix::from_rows(vec![row("b")]);
    let text = check(&write(&a), &b, &ctx(0)).to_string();
    assert!(text.contains('\n'), "control: several lines: {text:?}");
    assert!(!text.ends_with('\n'), "{text:?}");
}

// "`generate` sets `probed_at` to the `Context`'s time where the probe left it empty" (and keeps
// one the probe set); "runs the `Prober` (one check per provider and capability)"; "in the order
// of the providers and capabilities you gave".
#[test]
fn generate_stamps_only_empty_times_probes_each_pair_once_and_keeps_order() {
    let caps = [id("k.b"), id("k.a")];
    let two = [prov("zeta"), prov("alpha")];
    let p = Probes(AtomicUsize::new(0), None);
    let m = generate(&two, &caps, &p, &Matrix::new(), &ctx(100));
    assert_eq!(p.0.load(Ordering::SeqCst), 4);
    assert!(m.rows().iter().all(|r| r.evidence.probed_at == Some(100)));
    let order: Vec<(String, String)> = m
        .rows()
        .iter()
        .map(|r| (r.backend.clone(), r.subject.as_str().to_string()))
        .collect();
    let want = |b: &str, c: &str| (b.to_string(), c.to_string());
    assert_eq!(
        order,
        [
            want("zeta", "k.b"),
            want("zeta", "k.a"),
            want("alpha", "k.b"),
            want("alpha", "k.a")
        ]
    );
    let p2 = Probes(AtomicUsize::new(0), Some(7));
    let m2 = generate(&two, &caps, &p2, &Matrix::new(), &ctx(100));
    assert!(
        m2.rows().iter().all(|r| r.evidence.probed_at == Some(7)),
        "kept"
    );
}

// "without it the row reads back as `unverified (no evidence)`" (parse, then resolve).
#[test]
fn a_written_yes_without_a_probe_resolves_as_no_evidence() {
    let m = Matrix::from_rows(vec![yes("kv.get", "mem", Evidence::default())]);
    let back = parse(&write(&m)).unwrap().matrix;
    let r = resolve(&back, &prov("mem"), &id("kv.get"), &ctx(0), false);
    assert_eq!(r.state, State::Unverified(Why::NoEvidence));
    let with = Matrix::from_rows(vec![yes("kv.get", "mem", Evidence::probe("p"))]);
    let back2 = parse(&write(&with)).unwrap().matrix;
    assert_eq!(
        resolve(&back2, &prov("mem"), &id("kv.get"), &ctx(0), false).state,
        State::Yes,
        "control: with a probe it is yes"
    );
}

// "a written file stores it as `enabled` = `no` with the reason `UNVERIFIED: probe panicked`".
#[test]
fn a_panicked_probe_is_written_as_enabled_no_with_its_reason() {
    struct P;
    impl Prober for P {
        fn can_probe(&self, _: &Provider) -> bool {
            true
        }
        fn probe(&self, _: &Provider, _: &CapabilityId, _: &Context) -> Outcome {
            panic!("boom")
        }
    }
    let m = generate(&[prov("mem")], &[id("kv.get")], &P, &Matrix::new(), &ctx(0));
    let text = write(&m);
    let mut lines = text.lines();
    let cols: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let cells: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let at = |name: &str| cols.iter().position(|c| *c == name).unwrap();
    assert_eq!(cells[at("enabled")], "no");
    assert_eq!(cells[at("reason")], "UNVERIFIED: probe panicked");
}
