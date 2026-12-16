// SPDX-License-Identifier: MIT OR Apache-2.0
//! The hub card (`easyants-card.toml`) shows lines of an example file. This reads the card's own
//! `example_path` and `example_lines`, checks that the excerpt is a complete program, and runs
//! that program, so editing either the card or the file cannot leave a wrong or broken example.

use std::path::Path;

/// The card's example, compiled into this test so it runs here, not only when someone runs it.
/// The card must name exactly this path (checked below), so the file run is the file shown.
mod card_example {
    include!("../examples/card.rs");

    pub fn run() {
        main();
    }
}

fn field<'a>(card: &'a str, key: &str) -> &'a str {
    card.lines()
        .find_map(|l| l.strip_prefix(key)?.trim_start().strip_prefix('='))
        .unwrap_or_else(|| panic!("card has no `{key}`"))
        .trim()
}

#[test]
fn the_card_shows_a_complete_example_that_runs() {
    let card = include_str!("../easyants-card.toml");
    assert_eq!(field(card, "status"), "\"ready\"");
    // A ready card has no label: the hub shows `status_label` only in its "coming" row, and the old
    // not-ready wording ("unpublished fixes pending") read as jargon (hub trial 2026-12-16).
    assert!(!card.contains("status_label"));

    let path = field(card, "example_path").trim_matches('"');
    assert_eq!(
        path, "examples/card.rs",
        "the file run below is the file shown"
    );
    let range: Vec<usize> = field(card, "example_lines")
        .trim_matches(|c| c == '[' || c == ']')
        .split(',')
        .map(|n| n.trim().parse().unwrap())
        .collect();
    let (first, last) = (range[0], range[1]);

    // Read from disk by the card's own path, not a constant, so a changed card is what is tested.
    let src = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
    let lines: Vec<&str> = src.lines().collect();
    assert!(
        1 <= first && first <= last && last <= lines.len(),
        "range inside the file"
    );
    assert!(last - first < 10, "the hub shows at most 10 lines");
    let shown = &lines[first - 1..last];
    assert_eq!(shown[0], "use capant::*;", "starts at the `use`");
    assert!(shown.iter().any(|l| l.starts_with("fn main()")));
    assert_eq!(shown[shown.len() - 1], "}", "ends where `main` closes");
    assert!(
        shown.iter().any(|l| l.trim_start().starts_with("assert")),
        "asserts on the result"
    );
    assert!(shown.iter().any(|l| l.contains("Need::new")));

    card_example::run();
}
