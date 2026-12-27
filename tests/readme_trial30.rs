// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README states when `reordered` prints, the text of a wrong-field-count `ParseError`
//! and of an unwritable `ConfigError` (ROADMAP C124, reader trial 30).

use capant::*;

fn row(id: &str) -> Row {
    Row::capability(CapabilityId::new(id).unwrap(), "mem", "1", State::Yes)
        .evidence(Evidence::probe("p"))
}

#[test]
fn reordered_prints_only_when_nothing_is_missing_or_unexpected() {
    let ctx = Context::new(0, Config::new());
    // same lines, other order: reordered
    let swapped = check(
        &write(&Matrix::from_rows(vec![row("kv.a"), row("kv.b")])),
        &Matrix::from_rows(vec![row("kv.b"), row("kv.a")]),
        &ctx,
    );
    assert!(swapped.reordered && swapped.missing.is_empty() && swapped.unexpected.is_empty());
    // a line missing and another unexpected: not reordered, even if the common lines swap
    let mixed = check(
        &write(&Matrix::from_rows(vec![
            row("kv.a"),
            row("kv.b"),
            row("kv.c"),
        ])),
        &Matrix::from_rows(vec![row("kv.c"), row("kv.a"), row("kv.d")]),
        &ctx,
    );
    assert!(!mixed.reordered && mixed.missing.len() == 1 && mixed.unexpected.len() == 1);
    // a duplicated row in the committed file: warning, and reordered too (the line lists differ)
    let dup = check(
        &write(&Matrix::from_rows(vec![row("kv.a"), row("kv.a")])),
        &Matrix::from_rows(vec![row("kv.a")]),
        &ctx,
    );
    assert!(dup.reordered && dup.warnings.len() == 1);
    // control: an identical file is ok
    assert!(
        check(
            &write(&Matrix::from_rows(vec![row("kv.a")])),
            &Matrix::from_rows(vec![row("kv.a")]),
            &ctx
        )
        .is_ok()
    );

    let readme = include_str!("../README.md");
    for claim in [
        "`reordered` prints only when nothing is missing and nothing is unexpected, so a mix of a missing line, an unexpected line and a swap shows no `reordered` line",
        "a duplicated row in the committed file keeps both lines, so it prints its warning and also `reordered`",
    ] {
        assert!(readme.contains(claim), "README lacks: {claim}");
    }
}

#[test]
fn the_error_texts_are_the_ones_the_readme_gives() {
    let header = "subject_kind\tsubject\tbackend\tversion\tconfig\tenabled\treason\tmetadata\tnote";
    let bad = format!("{header}\ncapability\tkv.get\ta\n");
    assert_eq!(
        parse(&bad).err().unwrap().to_string(),
        "line 2: expected 9 fields, found 3"
    );
    let e = Config::new().with("bad;key", "v").unwrap_err();
    assert_eq!(
        e.to_string(),
        "config fact \"bad;key=v\" cannot be written as key=value text"
    );

    let readme = include_str!("../README.md");
    for claim in [
        "`line 2: expected 9 fields, found 3`",
        "`config fact \"bad;key=v\" cannot be written as key=value text`",
    ] {
        assert!(readme.contains(claim), "README lacks: {claim}");
    }
}
