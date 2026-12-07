// SPDX-License-Identifier: MIT OR Apache-2.0
//! C14: `parse` on adversarial text. Each case must return a `ParseError` (or a plain `Ok`
//! where the input is legal), never panic and never hang. Every case has a control: the same
//! shape with the one hostile element removed, which must parse.

use capant::*;
use std::sync::mpsc;
use std::time::Duration;

const H9: &str =
    "subject_kind\tsubject\tbackend\tversion\tconfig\tenabled\treason\tmetadata\tnote\n";
const GOOD: &str = "capability\tk\tb\t1\t\tyes\t\tprobe=p\t";

/// Run `f` on its own thread; a panic or a missed deadline fails the test.
fn bounded<T: Send + 'static>(secs: u64, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(Duration::from_secs(secs))
        .expect("parse panicked or did not finish in time")
}

fn file(rows: &[&str]) -> String {
    let mut s = H9.to_owned();
    for r in rows {
        s.push_str(r);
        s.push('\n');
    }
    s
}

#[test]
fn huge_lines_are_bounded_work_and_a_clean_answer() {
    let big = "x".repeat(8 << 20);
    // A huge malformed subject is a BadId, not a panic.
    let bad = big.to_uppercase();
    let t = file(&[&format!("capability\t{bad}\tb\t1\t\tyes\t\t\t")]);
    assert!(matches!(
        bounded(60, move || parse(&t)),
        Err(ParseError::BadId { line: 2, .. })
    ));
    // Control: ids have no length cap, so the same length in a well-formed id is accepted.
    let t = file(&[&format!("capability\t{big}\tb\t1\t\tyes\t\t\t")]);
    assert!(bounded(60, move || parse(&t)).is_ok());
    // A huge comment, a huge note and a huge metadata value are legal and kept.
    let t = format!("# {big}\n{H9}capability\tk\tb\t1\t\tyes\t\tprobe=p\t{big}\n");
    let p = bounded(60, move || parse(&t)).expect("huge note is legal");
    assert_eq!(p.matrix.rows().len(), 1);
    // A huge header (one giant unknown column) is legal; a huge row under it is a FieldCount.
    let t = format!("{}\t{big}\n{GOOD}\n", H9.trim_end());
    assert!(matches!(
        bounded(60, move || parse(&t)),
        Err(ParseError::FieldCount { line: 2, .. })
    ));
    // A line of 8 MiB of tabs: many empty fields, a FieldCount, quickly.
    let t = format!("{H9}{}\n", "\t".repeat(8 << 20));
    assert!(matches!(
        bounded(60, move || parse(&t)),
        Err(ParseError::FieldCount { line: 2, .. })
    ));
    // Control: the same file with ordinary lengths parses.
    assert!(parse(&file(&[GOOD])).is_ok());
}

#[test]
fn a_million_rows_parse_in_bounded_time_and_a_bad_last_row_is_named() {
    let build = |last: &str| {
        let mut s = String::with_capacity(60 << 20);
        s.push_str(H9);
        for i in 0..1_000_000u32 {
            s.push_str(&format!("capability\tk\tb{i}\t1\t\tyes\t\tprobe=p\t\n"));
        }
        s.push_str(last);
        s.push('\n');
        s
    };
    let t = build(GOOD);
    let p = bounded(120, move || parse(&t)).expect("1M rows");
    assert_eq!(p.matrix.rows().len(), 1_000_001);
    assert!(p.warnings.is_empty(), "control: distinct keys, no warnings");
    // Negative control: one malformed row at the very end is an error naming line 1_000_002.
    let t = build("capability\tk\tb\t1\t\tmaybe\t\t\t");
    assert!(matches!(
        bounded(120, move || parse(&t)),
        Err(ParseError::BadEnabled {
            line: 1_000_002,
            ..
        })
    ));
}

#[test]
fn a_million_identical_rows_warn_and_do_not_blow_up() {
    let mut t = String::from(H9);
    for _ in 0..1_000_000 {
        t.push_str(GOOD);
        t.push('\n');
    }
    let p = bounded(120, move || parse(&t)).expect("duplicates are legal");
    assert_eq!(p.warnings.len(), 999_999);
}

#[test]
fn nul_bytes_are_an_error_where_they_matter_and_kept_where_they_do_not() {
    let t = file(&["capability\tk\0\tb\t1\t\tyes\t\t\t"]);
    assert!(matches!(parse(&t), Err(ParseError::BadId { line: 2, .. })));
    let t = file(&["capability\tk\tb\t1\t\tyes\0\t\t\t"]);
    assert!(matches!(
        parse(&t),
        Err(ParseError::BadEnabled { line: 2, .. })
    ));
    let t = file(&["capability\tk\tb\t1\tk=\0\tyes\t\t\t"]);
    let _ = parse(&t); // legal or refused, never a panic
    let t = file(&["capability\tk\tb\t1\t\tyes\t\tprobe=p\tnote\0here"]);
    assert_eq!(parse(&t).expect("NUL in a note").matrix.rows().len(), 1);
    // A NUL as the whole file, and a NUL header.
    assert_eq!(parse("\0"), Err(ParseError::MissingColumn("subject_kind")));
    assert!(parse("\0\n").is_err());
    // Control: the same rows without the NUL.
    assert!(parse(&file(&[GOOD])).is_ok());
}

#[test]
fn invalid_utf8_stops_at_the_str_boundary_and_replacement_text_is_handled() {
    // `parse` takes `&str`: invalid UTF-8 cannot reach it. The caller's decode is what refuses.
    let mut bytes = file(&[GOOD]).into_bytes();
    bytes.splice(bytes.len() - 2..bytes.len() - 1, [0xff, 0xfe, 0xc0]);
    assert!(
        String::from_utf8(bytes.clone()).is_err(),
        "the bytes are not UTF-8"
    );
    // A lossy decode puts U+FFFD in the text; parse still answers, never panics.
    let lossy = String::from_utf8_lossy(&bytes).into_owned();
    let _ = parse(&lossy);
    let in_subject = file(&["capability\tk\u{fffd}\tb\t1\t\tyes\t\t\t"]);
    assert!(matches!(
        parse(&in_subject),
        Err(ParseError::BadId { line: 2, .. })
    ));
    // Control: valid UTF-8 non-ASCII in a note is kept.
    let t = file(&["capability\tk\tb\t1\t\tyes\t\tprobe=p\tnaïve \u{1F41C}"]);
    assert!(parse(&t).is_ok());
}

#[test]
fn crlf_lf_and_lone_cr_mixes_never_change_the_answer_silently() {
    let rows = [GOOD, "capability\tj\tb\t1\t\tno\tmissing\t\t"];
    let lf = file(&rows);
    let want = parse(&lf).unwrap().matrix;
    // All CRLF, and every alternation of CRLF / LF per line, parse to the same matrix.
    for mask in 0..8u32 {
        let mut t = String::new();
        for (i, line) in lf.lines().enumerate() {
            t.push_str(line);
            t.push_str(if mask >> i & 1 == 1 { "\r\n" } else { "\n" });
        }
        assert_eq!(parse(&t).unwrap().matrix, want, "mask {mask}");
    }
    // Several CRs before the newline are all stripped.
    let t = lf.replace('\n', "\r\r\n");
    assert_eq!(parse(&t).unwrap().matrix, want);
    // A lone CR inside a field is data, not a newline: it must be refused, not split a row.
    let t = file(&["capability\tk\tb\t1\t\tye\rs\t\t\t"]);
    assert!(matches!(
        parse(&t),
        Err(ParseError::BadEnabled { line: 2, .. })
    ));
    // A lone CR as the line separator makes one long line: a FieldCount or a header error.
    let t = lf.replace('\n', "\r");
    assert!(parse(&t).is_err());
    // No final newline is fine; control already parsed above.
    assert!(parse(lf.trim_end_matches('\n')).is_ok());
}

#[test]
fn duplicate_keys_are_errors_in_the_header_and_config_and_warnings_for_rows() {
    // Duplicate column.
    let t = H9.replace("note\n", "note\tnote\n");
    assert!(matches!(parse(&t), Err(ParseError::DuplicateColumn(c)) if c == "note"));
    // Duplicate key in config and in metadata.
    let t = file(&["capability\tk\tb\t1\ta=1;a=2\tyes\t\t\t"]);
    assert!(matches!(
        parse(&t),
        Err(ParseError::BadConfig {
            column: "config",
            error: ConfigError::DuplicateKey(_),
            ..
        })
    ));
    let t = file(&["capability\tk\tb\t1\t\tyes\t\tprobe=a;probe=b\t"]);
    assert!(matches!(
        parse(&t),
        Err(ParseError::BadConfig {
            column: "metadata",
            ..
        })
    ));
    // `probe` and `test` together are legal (the documented rule), not an error.
    let t = file(&["capability\tk\tb\t1\t\tyes\t\tprobe=a;test=b\t"]);
    assert!(parse(&t).is_ok());
    // Duplicate rows: kept, with a Warning naming the second one.
    let t = file(&[GOOD, GOOD]);
    let p = parse(&t).unwrap();
    assert_eq!(p.matrix.rows().len(), 2);
    assert!(matches!(
        p.warnings.as_slice(),
        [Warning::Duplicate { line: 3, .. }]
    ));
    // Control: distinct keys, no warning.
    assert!(
        parse(&file(&[GOOD, "capability\tk\tc\t1\t\tyes\t\tprobe=p\t"]))
            .unwrap()
            .warnings
            .is_empty()
    );
}
