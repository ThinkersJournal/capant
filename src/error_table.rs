//! The README lists every error and warning the crate can print (ROADMAP C125). This test walks
//! the enums with matches that name every variant and no wildcard, so a new variant breaks the
//! build here until it gets a sample, and a sample with no README row fails.
//! Inside the crate on purpose: the enums are `#[non_exhaustive]`, which only binds other crates.

use crate::*;

const H: &str = "subject_kind\tsubject\tbackend\tversion\tconfig\tenabled\treason\tmetadata\tnote";

fn config_name(e: &ConfigError) -> &'static str {
    match e {
        ConfigError::BadPair(_) => "ConfigError::BadPair",
        ConfigError::Unwritable(_) => "ConfigError::Unwritable",
        ConfigError::DuplicateKey(_) => "ConfigError::DuplicateKey",
    }
}

fn id_name(e: &IdError) -> &'static str {
    match e {
        IdError::Empty => "IdError::Empty",
        IdError::BadChar { .. } => "IdError::BadChar",
        IdError::BadDot => "IdError::BadDot",
    }
}

fn parse_name(e: &ParseError) -> &'static str {
    match e {
        ParseError::NoHeader => "ParseError::NoHeader",
        ParseError::MissingColumn(_) => "ParseError::MissingColumn",
        ParseError::DuplicateColumn(_) => "ParseError::DuplicateColumn",
        ParseError::FieldCount { .. } => "ParseError::FieldCount",
        ParseError::BadId { .. } => "ParseError::BadId",
        ParseError::BadEnabled { .. } => "ParseError::BadEnabled",
        ParseError::ReasonMismatch { .. } => "ParseError::ReasonMismatch",
        ParseError::BadConfig { .. } => "ParseError::BadConfig",
        ParseError::BadTimestamp { .. } => "ParseError::BadTimestamp",
    }
}

fn warning_name(e: &Warning) -> &'static str {
    match e {
        Warning::Duplicate { .. } => "Warning::Duplicate",
    }
}

fn check_name(e: &CheckError) -> &'static str {
    match e {
        CheckError::Unknown(_) => "CheckError::Unknown",
        CheckError::Rejected(_) => "CheckError::Rejected",
    }
}

fn perr(text: &str) -> ParseError {
    parse(text).err().unwrap()
}

fn id(s: &str) -> CapabilityId {
    CapabilityId::new(s).unwrap()
}

/// Every sample is produced by real input through the public API, as the README table says.
fn samples() -> Vec<(&'static str, String)> {
    let mut v: Vec<(&'static str, String)> = Vec::new();
    let mut add = |name: &'static str, text: String| v.push((name, text));

    for e in [
        Config::parse("mode").unwrap_err(),
        Config::new().with("bad;key", "v").unwrap_err(),
        Config::parse("a=1;a=2").unwrap_err(),
    ] {
        add(config_name(&e), e.to_string());
    }
    for e in [
        CapabilityId::new("").unwrap_err(),
        CapabilityId::new("KV").unwrap_err(),
        CapabilityId::new("kv..get").unwrap_err(),
    ] {
        add(id_name(&e), e.to_string());
    }
    let row = |cells: &str| format!("{H}\n{cells}\n");
    for e in [
        perr(""),
        perr("subject_kind\tsubject\n"),
        perr(&format!("{H}\tnote\n")),
        perr(&row("capability\tkv.get\ta")),
        perr(&row("capability\tKV\ta\t1\t\tyes\t\tprobe=p\t")),
        perr(&row("capability\tkv.get\ta\t1\t\tmaybe\t\tprobe=p\t")),
        perr(&row("capability\tkv.get\ta\t1\t\tno\t\t\t")),
        perr(&row("capability\tkv.get\ta\t1\tmode\tyes\t\tprobe=p\t")),
        perr(&format!(
            "{H}\tprobed_at\ncapability\tkv.get\ta\t1\t\tyes\t\tprobe=p\t\tyesterday\n"
        )),
    ] {
        add(parse_name(&e), e.to_string());
    }
    let twice = Matrix::from_rows(vec![
        Row::capability(id("kv.get"), "a", "1", State::Yes).evidence(Evidence::probe("p")),
        Row::capability(id("kv.get"), "a", "1", State::Yes).evidence(Evidence::probe("p")),
    ]);
    let w = parse(&write(&twice)).unwrap().warnings.remove(0);
    add(warning_name(&w), w.to_string());

    let table = vec![
        Provider::new("a", vec![Surface::new("a", "1", Config::new())]).unwrap(),
        Provider::new("b", vec![Surface::new("b", "1", Config::new())]).unwrap(),
    ];
    let need = Need::new(vec![id("kv.get")]);
    let ctx = Context::new(0, Config::new());
    let rows =
        vec![Row::capability(id("kv.get"), "a", "1", State::Yes).evidence(Evidence::probe("p"))];
    let eval = evaluate(&table, &need, &Matrix::from_rows(rows), &ctx).unwrap();
    for e in [eval.check("zz").unwrap_err(), eval.check("b").unwrap_err()] {
        add(check_name(&e), e.to_string());
    }
    add("Unmet", {
        let none = evaluate(&table, &need, &Matrix::new(), &ctx).unwrap();
        none.satisfying_or_unmet().unwrap_err().to_string()
    });
    add("Unmet (no provider)", {
        let empty = evaluate(&[], &need, &Matrix::new(), &ctx).unwrap();
        empty.satisfying_or_unmet().unwrap_err().to_string()
    });
    add(
        "NoSurface",
        Provider::new("p", vec![]).unwrap_err().to_string(),
    );
    add(
        "DuplicateProvider",
        evaluate(
            &[table[0].clone(), table[0].clone()],
            &need,
            &Matrix::new(),
            &ctx,
        )
        .unwrap_err()
        .to_string(),
    );
    v
}

#[test]
fn every_error_and_warning_text_is_a_row_in_the_readme_table() {
    let readme = include_str!("../README.md").replace("\r\n", "\n");
    let s = samples();
    // all 22 variants and forms are sampled once (a new variant breaks the matches above)
    assert_eq!(s.len(), 3 + 3 + 9 + 1 + 2 + 2 + 1 + 1, "{s:#?}");
    let mut names: Vec<&str> = s.iter().map(|(n, _)| *n).collect();
    names.sort();
    names.dedup();
    assert_eq!(
        names.len(),
        s.len(),
        "a variant sampled twice or a form repeated"
    );
    for (name, text) in &s {
        let row = format!("| `{name}` | `` {text} `` |");
        assert!(readme.contains(&row), "README lacks the row: {row}");
    }
    // control: a row with a wrong text is not there
    assert!(
        !readme.contains("| `ParseError::FieldCount` | `` line 2: expected 8 fields, found 3 `` |")
    );
}
