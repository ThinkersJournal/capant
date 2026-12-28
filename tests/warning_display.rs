// SPDX-License-Identifier: MIT OR Apache-2.0
//! `Warning` prints the same text the `Report` line carries (ROADMAP C112).

use capant::*;

fn id(s: &str) -> CapabilityId {
    CapabilityId::new(s).unwrap()
}

fn row() -> Row {
    Row::capability(id("kv.get"), "a", "1", State::Yes).evidence(Evidence::probe("p"))
}

#[test]
fn a_warning_displays_as_the_report_line_says() {
    let twice = Matrix::from_rows(vec![row(), row()]);
    let parsed = parse(&write(&twice)).unwrap();
    assert_eq!(parsed.warnings.len(), 1);
    let w = &parsed.warnings[0];
    let text = w.to_string();
    assert!(text.starts_with("line 3: duplicate row "), "{text}");

    // The report line is the same text behind its field name.
    let fresh = Matrix::from_rows(vec![row()]);
    let report = check(&write(&twice), &fresh, &Context::new(0, Config::new()));
    assert!(
        report
            .to_string()
            .contains(&format!("warnings (committed file): {text}")),
        "{report}"
    );
}
