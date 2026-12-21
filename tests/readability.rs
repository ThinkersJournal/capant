// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a first-time user needs to read the answers (ROADMAP C11-C13).

use capant::*;

fn id(s: &str) -> CapabilityId {
    CapabilityId::new(s).unwrap()
}

fn row(backend: &str, version: &str) -> Row {
    Row::capability(id("kv.get"), backend, version, State::Yes).evidence(Evidence::probe("p"))
}

fn provider(name: &str, version: &str, config: Config) -> Provider {
    Provider::new(name, vec![Surface::new(name, version, config)]).unwrap()
}

fn ctx() -> Context {
    Context::new(0, Config::new())
}

#[test]
fn a_report_names_each_failing_field_and_the_direction() {
    let report = |committed: &Matrix, fresh: &Matrix| check(&write(committed), fresh, &ctx());
    let a = Matrix::from_rows(vec![row("a", "1")]);
    let b = Matrix::from_rows(vec![row("b", "1")]);
    // Control: a matching file prints `ok` and nothing else.
    assert_eq!(report(&a, &a).to_string(), "ok");

    let text = report(&a, &b).to_string();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(lines[0].starts_with("missing (in the fresh run, not in the committed file): "));
    assert!(lines[0].contains("\tb\t"), "{text}");
    assert!(lines[1].starts_with("unexpected (in the committed file, not in the fresh run): "));
    assert!(lines[1].contains("\ta\t"), "{text}");

    let both = Matrix::from_rows(vec![row("a", "1"), row("b", "1")]);
    let swapped = Matrix::from_rows(vec![row("b", "1"), row("a", "1")]);
    assert!(
        report(&both, &swapped)
            .to_string()
            .starts_with("reordered: ")
    );

    let twice = Matrix::from_rows(vec![row("a", "1"), row("a", "1")]);
    assert!(
        report(&twice, &a)
            .to_string()
            .contains("warnings (committed file): line 3: duplicate row")
    );

    let refused = check("", &a, &ctx()).to_string();
    assert!(
        refused.starts_with("parse_error (committed file refused): "),
        "{refused}"
    );

    let old = Matrix::from_rows(vec![row("a", "1").evidence(Evidence::probe("p").at(0))]);
    let mut late = Context::new(100, Config::new());
    late.policy.max_age_secs = Some(10);
    let text = check(&write(&old), &old, &late).to_string();
    assert_eq!(text, "stale (committed yes): kv.get on a");
}

#[test]
fn rejected_is_exactly_what_satisfying_leaves_out() {
    let table = [
        provider("none", "1", Config::new()),
        provider("good", "1", Config::new()),
        provider("also_none", "1", Config::new()),
    ];
    let matrix = Matrix::from_rows(vec![row("good", "1")]);
    let eval = evaluate(&table, &Need::new(vec![id("kv.get")]), &matrix, &ctx()).unwrap();
    let names = |v: Vec<&Entry>| v.iter().map(|e| e.provider.clone()).collect::<Vec<_>>();
    assert_eq!(names(eval.rejected().collect()), ["none", "also_none"]);
    // Control: the qualifying one is on the other side.
    assert_eq!(names(eval.satisfying().collect()), ["good"]);
}

#[test]
fn a_no_row_rejection_says_where_rows_do_exist() {
    let matrix = Matrix::from_rows(vec![
        row("m", "1"),
        row("m", "1"),
        row("m", "3").config(Config::new().with("os", "linux").unwrap()),
        row("other", "2"),
    ]);
    let ask =
        |p: Provider| evaluate(&[p], &Need::new(vec![id("kv.get")]), &matrix, &ctx()).unwrap();

    let eval = ask(provider("m", "2", Config::new()));
    let hint = "rows exist for m version 1; m version 3 with os=linux";
    assert_eq!(
        eval.explain("m").unwrap(),
        [format!("kv.get: unverified (no row) [{hint}]")]
    );
    assert_eq!(
        eval.check("m").unwrap_err().to_string(),
        format!("provider `m` is not certified for: kv.get [unverified (no row)] ({hint})")
    );
    assert_eq!(
        eval.satisfying_or_unmet().unwrap_err().to_string(),
        format!("no provider satisfies the need: [m: kv.get unverified(no row) ({hint})]")
    );

    // A config mismatch alone is reported too.
    let eval = ask(provider(
        "m",
        "3",
        Config::new().with("os", "windows").unwrap(),
    ));
    let place = &eval.entries()[0].outcomes[0].elsewhere;
    assert!(place.iter().any(|s| s.version == "3"), "{place:?}");

    // Controls: no rows for the backend at all, and a row that does match, give no hint.
    let eval = ask(provider("absent", "1", Config::new()));
    assert_eq!(
        eval.explain("absent").unwrap(),
        ["kv.get: unverified (no row)"]
    );
    let eval = ask(provider("m", "1", Config::new()));
    assert!(eval.entries()[0].outcomes[0].elsewhere.is_empty());
}
