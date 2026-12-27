// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README states what a refused committed file reports and the shape of `satisfying_or_unmet`
//! (ROADMAP C131, the two guesses reader 31 made that held).

use capant::*;

fn id() -> CapabilityId {
    CapabilityId::new("kv.get").unwrap()
}

#[test]
fn a_refused_committed_file_reports_only_its_parse_error() {
    let fresh = Matrix::from_rows(vec![
        Row::capability(id(), "a", "1", State::Yes).evidence(Evidence::probe("p")),
    ]);
    let ctx = Context::new(0, Config::new());
    let report = check("", &fresh, &ctx);
    assert!(report.parse_error.is_some());
    assert!(report.missing.is_empty() && report.unexpected.is_empty() && !report.reordered);
    assert_eq!(report.to_string().lines().count(), 1);
    // control: a readable empty-bodied file against the same fresh matrix does list `missing`
    let header =
        "subject_kind\tsubject\tbackend\tversion\tconfig\tenabled\treason\tmetadata\tnote\n";
    assert_eq!(check(header, &fresh, &ctx).missing.len(), 1);

    let readme = include_str!("../README.md");
    assert!(
        readme.contains("A refused committed file reports only its `parse_error` line: nothing is compared, so there is no `missing`, `unexpected` or `reordered` line"),
        "README lacks the refused-file sentence"
    );
}

#[test]
fn satisfying_or_unmet_has_the_documented_shape() {
    let table = vec![Provider::new("a", vec![Surface::new("a", "1", Config::new())]).unwrap()];
    let need = Need::new(vec![id()]);
    let ctx = Context::new(0, Config::new());
    let rows = vec![Row::capability(id(), "a", "1", State::Yes).evidence(Evidence::probe("p"))];
    let ok = evaluate(&table, &need, &Matrix::from_rows(rows), &ctx).unwrap();
    let entries: Vec<&Entry> = ok.satisfying_or_unmet().unwrap();
    assert_eq!(entries[0].provider, "a");
    let none = evaluate(&table, &need, &Matrix::new(), &ctx).unwrap();
    let unmet: Unmet = none.satisfying_or_unmet().unwrap_err();
    let _: &dyn std::error::Error = &unmet;
    assert!(
        unmet
            .to_string()
            .starts_with("no provider satisfies the need:")
    );

    let readme = include_str!("../README.md");
    assert!(
        readme.contains("`satisfying_or_unmet()` returns `Result<Vec<&Entry>, Unmet>`: the satisfying entries best first, or an `Unmet` (it implements `Display` and `std::error::Error`) naming what each provider lacks"),
        "README lacks the satisfying_or_unmet sentence"
    );
}
