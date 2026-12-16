// SPDX-License-Identifier: MIT OR Apache-2.0
//! The hub card (`easyants-card.toml`) names an example excerpt by line range. If the example
//! file moves or is edited, the hub build would fail or show the wrong lines; this catches it here.

fn field<'a>(card: &'a str, key: &str) -> &'a str {
    card.lines()
        .find_map(|l| l.strip_prefix(key)?.trim_start().strip_prefix('='))
        .unwrap_or_else(|| panic!("card has no `{key}`"))
        .trim()
}

#[test]
fn the_card_example_range_exists_fits_ten_lines_and_is_the_code_we_mean() {
    let card = include_str!("../easyants-card.toml");
    assert_eq!(field(card, "status"), "\"ready\"");
    // A ready card has no label: the hub shows `status_label` only in its "coming" row, and the old
    // not-ready wording ("unpublished fixes pending") read as jargon (hub trial 2026-12-16).
    assert!(!card.contains("status_label"));
    assert_eq!(field(card, "example_path"), "\"examples/select/main.rs\"");
    let range: Vec<usize> = field(card, "example_lines")
        .trim_matches(|c| c == '[' || c == ']')
        .split(',')
        .map(|n| n.trim().parse().unwrap())
        .collect();
    let (first, last) = (range[0], range[1]);
    let src = include_str!("../examples/select/main.rs");
    let lines: Vec<&str> = src.lines().collect();
    assert!(
        1 <= first && first <= last && last <= lines.len(),
        "range inside the file"
    );
    assert!(last - first < 10, "the hub shows at most 10 lines");
    let shown = lines[first - 1..last].join("\n");
    assert!(
        shown.contains("Need::new"),
        "the excerpt shows declaring a need"
    );
    assert!(shown.contains("Provider::new"), "and the providers");
}
