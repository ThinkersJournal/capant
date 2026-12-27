// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README states the layout of what `write` returns (ROADMAP C118).

use capant::*;

fn row() -> Row {
    Row::capability(CapabilityId::new("kv.get").unwrap(), "a", "1", State::Yes)
        .evidence(Evidence::probe("p"))
}

#[test]
fn write_starts_with_the_nine_column_header_and_ends_every_line_with_a_line_feed() {
    let text = write(&Matrix::from_rows(vec![row(), row()]));
    let first = text.lines().next().unwrap();
    assert_eq!(
        first,
        "subject_kind\tsubject\tbackend\tversion\tconfig\tenabled\treason\tmetadata\tnote"
    );
    assert_eq!(text.lines().count(), 3, "one header line, two rows");
    assert!(text.ends_with('\n') && !text.ends_with("\n\n"));
    assert!(!text.contains('\r'));

    let readme = include_str!("../README.md");
    for claim in [
        "the first line of `write`'s text is the header, the nine required column names joined by tabs",
        "every line, the header included, ends with a line feed (`\\n`, never `\\r\\n`), so the text ends with a newline",
    ] {
        assert!(readme.contains(claim), "README lacks: {claim}");
    }
    // Control: a header that does not match is not in the README.
    assert!(!readme.contains("the first line of `write`'s text is the header, the ten"));
}
