// SPDX-License-Identifier: MIT OR Apache-2.0
//! `Cargo.toml` metadata agrees with what the README says (ROADMAP C129): the minimum Rust version
//! and edition the README states are the ones the manifest sets and CI's msrv job runs, and the
//! description and the README's opening lines make the same promise.

fn manifest_value(key: &str) -> String {
    let manifest = include_str!("../Cargo.toml");
    let line = manifest
        .lines()
        .find(|l| l.starts_with(&format!("{key} =")))
        .unwrap_or_else(|| panic!("Cargo.toml has no `{key} =` line"));
    line.split_once('=')
        .unwrap()
        .1
        .trim()
        .trim_matches('"')
        .to_owned()
}

#[test]
fn the_readme_states_the_minimum_rust_version_and_edition_the_manifest_sets() {
    let readme = include_str!("../README.md");
    let msrv = manifest_value("rust-version");
    let edition = manifest_value("edition");
    assert_eq!(
        msrv, "1.88",
        "update the README sentence and this test together"
    );
    assert_eq!(edition, "2024");
    let claim = format!("(`{msrv}`; the crate is edition {edition})");
    let alt = format!("({msrv}; the crate is edition {edition})");
    assert!(
        readme.contains(&claim) || readme.contains(&alt),
        "README lacks the msrv and edition sentence for {msrv} / {edition}"
    );
    // control: a version the manifest does not set is not in that sentence
    assert!(!readme.contains("(1.87; the crate is edition"));
}

#[test]
fn ci_runs_the_msrv_the_manifest_sets() {
    let ci = include_str!("../.github/workflows/ci.yml");
    let msrv = manifest_value("rust-version");
    assert!(ci.contains(&msrv), "ci.yml never mentions rust {msrv}");
    assert!(!ci.contains("1.87"), "control: ci.yml names no other msrv");
}

#[test]
fn the_description_and_the_readme_opening_make_the_same_promise() {
    let description = manifest_value("description");
    let readme = include_str!("../README.md");
    let opening: String = readme.lines().skip(2).take(1).collect();
    for word in ["NEED", "evidence"] {
        assert!(
            description.contains(word),
            "description lacks `{word}`: {description}"
        );
        assert!(
            opening.contains(word),
            "README opening lacks `{word}`: {opening}"
        );
    }
    // control: a word in neither
    assert!(!description.contains("blockchain") && !opening.contains("blockchain"));
}
