// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README clauses left open in `docs/README-CLAIMS-VS-TESTS.md`: the shape of an `explain()`
//! line, whole file lines in a `Report`, the `select` example's output, the status line.

use capant::*;
use std::process::Command;

fn id(s: &str) -> CapabilityId {
    CapabilityId::new(s).unwrap()
}

// `time::format` clamps to years 0000 to 9999 rather than write a form the reader refuses.
#[test]
fn time_format_clamps_to_the_readable_years_and_round_trips_the_ends() {
    assert_eq!(time::format(i64::MAX), "9999-12-31T23:59:59Z");
    assert_eq!(time::format(i64::MIN), "0000-01-01T00:00:00Z");
    assert_eq!(time::parse("9999-12-31T23:59:59Z"), Some(253_402_300_799));
    assert_eq!(time::format(253_402_300_799), "9999-12-31T23:59:59Z");
    assert_eq!(
        time::format(253_402_300_800),
        "9999-12-31T23:59:59Z",
        "one past the end"
    );
}

// README: an `explain()` line is `id: state`, then ` [inherited]`, then the evidence in
// parentheses; the evidence is `probe`, `tool`, `at`, then the environment.
#[test]
fn an_explain_line_orders_its_parts_and_its_evidence() {
    let win = Config::new().with("os", "windows").unwrap();
    let ev = Evidence::probe("p")
        .tool_version("2")
        .at(5)
        .environment(Config::new().with("os", "linux").unwrap())
        .inherited_from(win);
    let row = Row::capability(id("k"), "mem", "1", State::Yes).evidence(ev);
    let m = Matrix::from_rows(vec![row]);
    let prov = Provider::new("mem", vec![Surface::new("mem", "1", Config::new())]).unwrap();
    let ctx = Context::new(5, Config::new().with("os", "linux").unwrap());
    let need = Need::new(vec![id("k")]).allow_inherited();
    let e = evaluate(std::slice::from_ref(&prov), &need, &m, &ctx).unwrap();
    let line = e.entries()[0].outcomes[0].explain();
    assert_eq!(
        line,
        "k: yes [inherited] (probe p, tool 2, at 5, env os=linux, inherited from os=windows)"
    );
    // Control: without the origin there is no mark and no `inherited from` part.
    let plain = Row::capability(id("k"), "mem", "1", State::Yes)
        .evidence(Evidence::probe("p").tool_version("2").at(5));
    let e2 = evaluate(&[prov], &need, &Matrix::from_rows(vec![plain]), &ctx).unwrap();
    assert_eq!(
        e2.entries()[0].outcomes[0].explain(),
        "k: yes (probe p, tool 2, at 5)"
    );
}

// README: the lines of a `Report`'s `missing` and `unexpected` are whole file lines.
#[test]
fn missing_and_unexpected_are_whole_lines_of_the_written_file() {
    let row =
        |b: &str| Row::capability(id("kv.get"), b, "1", State::Yes).evidence(Evidence::probe("p"));
    let a = Matrix::from_rows(vec![row("a")]);
    let b = Matrix::from_rows(vec![row("b")]);
    let report = check(&write(&a), &b, &Context::new(0, Config::new()));
    let data = |m: &Matrix| write(m).lines().nth(1).unwrap().to_string();
    assert_eq!(report.missing, vec![data(&b)]);
    assert_eq!(report.unexpected, vec![data(&a)]);
    // With a `probed_at` in the file the line has that cell left out, so it is no longer the file
    // line itself (control for the sentence's qualifier).
    let timed = Matrix::from_rows(vec![
        Row::capability(id("kv.get"), "a", "1", State::Yes).evidence(Evidence::probe("p").at(9)),
    ]);
    let r2 = check(&write(&timed), &b, &Context::new(0, Config::new()));
    let file_line = write(&timed).lines().nth(1).unwrap().to_string();
    assert_eq!(r2.unexpected.len(), 1);
    assert_ne!(
        r2.unexpected[0], file_line,
        "the probed_at cell is left out"
    );
    assert!(file_line.contains("1970-01-01T00:00:09Z"));
    assert!(!r2.unexpected[0].contains("1970-01-01T00:00:09Z"));
}

// README: `cargo run --example select` shows a whole selection with the reasons for each
// rejection.
#[test]
fn the_select_example_prints_the_selection_and_the_reasons() {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .args(["run", "-q", "--example", "select"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "ok sqlite", "{text}");
    assert_eq!(*lines.last().unwrap(), "use sqlite", "{text}");
    let no = lines
        .iter()
        .position(|l| *l == "no mem")
        .expect("a rejected provider");
    assert!(
        lines[no + 1..]
            .iter()
            .any(|l| l.contains("kv.durable: no (missing)")),
        "{text}"
    );
    assert!(
        lines.contains(&"ok files"),
        "control: a second qualifying provider: {text}"
    );
}

// README: "Status: early release (0.x)".
#[test]
fn the_status_line_matches_the_crate_version() {
    let cargo = include_str!("../Cargo.toml");
    let readme = include_str!("../README.md");
    assert!(cargo.lines().any(|l| l.starts_with("version = \"0.")));
    assert!(readme.contains("Status: early release (before 1.0)"));
}
