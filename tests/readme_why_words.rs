// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README gives the words each `Why` prints, and they are the words it prints (ROADMAP C116).

use capant::Why;

#[test]
fn the_readme_words_for_each_why_are_what_display_prints() {
    let table = [
        ("NoRow", Why::NoRow, "no row"),
        ("NoEvidence", Why::NoEvidence, "no evidence"),
        ("Stale", Why::Stale, "stale"),
        (
            "OtherEnvironment",
            Why::OtherEnvironment,
            "other environment",
        ),
        ("NoControl", Why::NoControl, "no control"),
        ("NotSetUp", Why::NotSetUp, "not set up"),
        ("Untested", Why::Untested, "untested"),
        ("Other", Why::Other("free text".to_owned()), "free text"),
    ];
    let readme = include_str!("../README.md");
    for (name, why, words) in table {
        assert_eq!(why.to_string(), words, "{name}");
        let claim = format!("`{name}` prints `{words}`");
        if name == "Other" {
            assert!(
                readme.contains("`Other(String)` prints its text"),
                "README lacks the Other claim"
            );
        } else {
            assert!(readme.contains(&claim), "README lacks: {claim}");
        }
    }
    // Control: a claim for words no variant prints is not in the README.
    assert!(!readme.contains("`Stale` prints `old`"));
}
