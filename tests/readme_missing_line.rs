// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README states what a `missing` or `unexpected` line holds (ROADMAP C119).

use capant::*;

fn row(backend: &str, at: Option<i64>) -> Row {
    let ev = match at {
        Some(t) => Evidence::probe("p").at(t),
        None => Evidence::probe("p"),
    };
    Row::capability(
        CapabilityId::new("kv.get").unwrap(),
        backend,
        "1",
        State::Yes,
    )
    .evidence(ev)
}

#[test]
fn a_missing_line_is_the_tab_separated_file_line_without_a_probed_at_cell() {
    let ctx = Context::new(0, Config::new());
    let committed = Matrix::from_rows(vec![row("a", Some(5))]);
    let fresh = Matrix::from_rows(vec![row("b", Some(7))]);
    let report = check(&write(&committed), &fresh, &ctx).to_string();
    let lines: Vec<&str> = report.lines().collect();
    let missing = lines[0]
        .strip_prefix("missing (in the fresh run, not in the committed file): ")
        .unwrap();
    // The same row written with no time: the file line has no probed_at cell at all.
    let expected = write(&Matrix::from_rows(vec![row("b", None)]));
    assert_eq!(missing, expected.lines().nth(1).unwrap());
    assert_eq!(missing.split('\t').count(), 9, "nine cells, tab-separated");
    assert!(missing.contains('\t') && !missing.contains("1970"));
    // Control: the committed file's own line (written with the time) has a tenth cell.
    assert_eq!(
        write(&fresh).lines().nth(1).unwrap().split('\t').count(),
        10
    );

    let readme = include_str!("../README.md");
    let claim = "after its prefix, a `missing` or `unexpected` line is the row exactly as `write` writes it with no time (nine cells separated by tabs, no `probed_at` cell)";
    assert!(readme.contains(claim), "README lacks: {claim}");
    assert!(!readme.contains("a `missing` line is ten cells"));
}
