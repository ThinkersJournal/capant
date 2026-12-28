// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README states the exact prefix of each `Report` line and the key of a duplicate (ROADMAP C122).

use capant::*;

fn id() -> CapabilityId {
    CapabilityId::new("kv.get").unwrap()
}

fn row(backend: &str) -> Row {
    Row::capability(id(), backend, "1", State::Yes).evidence(Evidence::probe("p"))
}

#[test]
fn the_readme_prefixes_are_the_ones_report_prints() {
    let ctx = Context::new(0, Config::new());
    let a = Matrix::from_rows(vec![row("a")]);
    let b = Matrix::from_rows(vec![row("b")]);
    let text = check(&write(&a), &b, &ctx).to_string();
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("missing (in the fresh run, not in the committed file): "));
    assert!(lines[1].starts_with("unexpected (in the committed file, not in the fresh run): "));
    let twice = Matrix::from_rows(vec![row("a"), row("a")]);
    let dup = parse(&write(&twice)).unwrap().warnings[0].to_string();
    assert_eq!(dup, "line 3: duplicate row capability `kv.get` on `a` 1 []");

    let readme = include_str!("../README.md");
    for claim in [
        "`missing (in the fresh run, not in the committed file): `",
        "`unexpected (in the committed file, not in the fresh run): `",
        "`warnings (committed file): `",
        "`parse_error (committed file refused): `",
        "`stale (committed yes): `",
        "`reordered: same lines as the fresh run, in another order`",
        "the key in a duplicate warning is the subject kind, the subject in backticks, `on`, the backend in backticks, the version and the config in square brackets, as in ``line 3: duplicate row capability `kv.get` on `a` 1 []``",
    ] {
        assert!(readme.contains(claim), "README lacks: {claim}");
    }
    assert!(!readme.contains("`missing: `"));
}
