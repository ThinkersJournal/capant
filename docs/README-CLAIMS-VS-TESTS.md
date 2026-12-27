# README claims against tests

Each behaviour clause of `README.md` (147 clauses) with the test that would fail if it were false, or none. Taken at commit `e69ea40`. The first table was drafted by a Sonnet reader from the README and the tests without running anything; I checked that every cited function name exists by `grep` (52 names; 2 are prefixes of `rule3_...` and `rule4_...` tests and 3 are Python tests in `tools/test_coverage_check.py`). Names verified, assertions sampled: I broke 10 pinned rows by hand (one line of `src/` each, the named test must fail) and 9 of the 10 failed the named test; the tenth, the upper clamp of `time::format`, is not a README clause. The other pinned rows are not mutation-proven: PINNED means "a named test covers it". Rows citing the `tools/` Python tests are counted as PINNED although `cargo test` does not run them. The mutation run over `src/` (432 tested, 0 missed, ROADMAP C104) is a separate, stronger check of the code, not of these sentences.

# README claims vs tests (capant-wt-withresult @ e69ea40)

Blocks: B1 = README lines 5-24, B2 = 30-51, B3 = 57-67, B4 = 71-84, B5 = 90-95, B6 = 101-124, B7 = 129-153, B8 = 157-193 (all compiled and run by `ReadmeDoctests`, src/lib.rs:30-32). The `text` block at 210-213 is not a doctest.
Unit tests are in src/{config,file,id,state,time}.rs. All test fn names below were read in the files (grep/Read), not recalled.

| README line | clause | test | verdict |
|---|---|---|---|
| 3 | providers record what they can do, with evidence; CapAnt returns qualifying providers, ranked | README doctest B1, B6; tests/engine.rs::rule3_order_of_preference_decides_and_explanations_name_the_need | PINNED |
| 3 | says why each other provider did not qualify | README doctest B1 (`why.contains("kv.get [unverified (no row)]")`); tests/readability.rs::a_no_row_rejection_says_where_rows_do_exist | PINNED |
| 3 | no evidence means `unverified`, never "probably yes" | tests/engine.rs::rule1_yes_requires_recorded_evidence; README doctest B2 | PINNED |
| 3 | a `Yes` only counts with the probe that showed it | tests/engine.rs::rule1_yes_requires_recorded_evidence | PINNED |
| 26 | this block is compiled and run by `cargo test` | src/lib.rs `ReadmeDoctests` (include_str of README) | PINNED (by the mechanism; no test asserts the include itself) |
| 26 | `Context::new(now, environment)`; `now` is seconds since epoch | README doctest B1 | PINNED-BY-COMPILE |
| 26 | rows never age unless `policy.max_age_secs` is set | tests/completeness.rs::rows_age_only_when_a_window_is_set_and_now_zero_does_not_stop_it | PINNED |
| 26 | "any 0.1.18 or later runs this text" | none | UNTESTED |
| 28 | a `Yes` with no probe is `unverified`, not a quiet pass | README doctest B2 (`"unverified (no evidence)"`); tests/engine.rs::rule1_yes_requires_recorded_evidence | PINNED |
| 28 | a `Yes` older than your window is `unverified` | README doctest B2 (`"unverified (stale)"`, `"yes"` control); tests/engine.rs::rule2_stale_rows_degrade_and_only_yes_degrades | PINNED |
| 53 | `resolve` returns a `Resolved` with public fields `state` | README doctest B2 (`.state`); tests/engine.rs::state_of | PINNED-BY-COMPILE |
| 53 | `Resolved` public fields `inherited`, `evidence`, `elsewhere` | none reads them on a `Resolved` (tests/readability.rs reads `elsewhere` on `NeedOutcome`, not `Resolved`) | UNTESTED |
| 53 | `Resolved` is `#[non_exhaustive]` | none | UNTESTED |
| 53 | `Row` has public fields subject_kind, subject (`CapabilityId`), backend, version, config, state, evidence (`Evidence`), note (`String`), metadata, extra | README doctest B3 (backend, state, subject, evidence); tests/completeness.rs::a_row_that_would_read_as_a_comment_is_refused_not_dropped (sets subject_kind); tests/roundtrip_sweep.rs (note, metadata); tests/file.rs::optional_and_unknown_columns_are_read_by_name_and_kept (`extra`, `.get("from").map(String::as_str)`) | PINNED-BY-COMPILE |
| 53 | `Evidence` has `probe`, `tool_version`, `environment`, `probed_at` (`Option<i64>`), `inherited_from` | tests/file.rs::optional_and_unknown_columns_are_read_by_name_and_kept (all five, `probed_at == Some(1_700_000_000)`) | PINNED-BY-COMPILE |
| 53 | `write(&Matrix)` returns a `String` | tests/file.rs::rule4_generate_write_parse_write_is_byte_identical_and_check_passes | PINNED-BY-COMPILE |
| 53 | `Evidence::probe` is an `Option<String>` | tests/roundtrip_sweep.rs::the_readmes_hand_written_rows_parse_as_it_says (`.probe.as_deref()`, `None` control) | PINNED-BY-COMPILE |
| 53 | `time::format(secs)` takes `i64`, returns `YYYY-MM-DDTHH:MM:SSZ` text | src/time.rs unit test `known_instants`, `round_trips_across_centuries_and_leap_rules` | PINNED |
| 53 | `Provider` is `Clone` | none (`Policy` is cloned in B8; no test clones a `Provider`) | UNTESTED |
| 53 | `resolve(&Matrix, &Provider, &CapabilityId, &Context, allow_inherited: bool)` is the full call; examples pass `false` | README doctest B2; tests/completeness.rs::a_future_dated_yes_is_stale_past_the_window | PINNED-BY-COMPILE |
| 53 | `Evidence::probe(..).at(t)` writes its `probed_at` column | tests/file.rs::optional_and_unknown_columns_are_read_by_name_and_kept (`ok(&write(..)).matrix == p.matrix` fails if the column were dropped); tests/file.rs::rule4_check_fails_on_a_flipped_cell_and_ignores_only_probed_at (`write(&later) != text`) | PARTIAL (round-trip and text-differs only; no assertion on the column text) |
| 53 | `Row`, `Evidence`, `Resolved`, `Report` all implement `Debug` | tests/file.rs::carried_rows_are_listed_but_a_tampered_one_does_not_fail_check (`{report:?}`); `assert_eq!` on `Row`/`Evidence` | PARTIAL (`Resolved` Debug never used) |
| 53 | `Report::is_ok()` is public | README doctest B8; tests/file.rs::rule4_* | PINNED-BY-COMPILE |
| 53 | a probe that panics gives in-memory state `unverified (probe panicked)` | tests/completeness.rs::a_panicking_probe_is_unverified_and_the_run_goes_on | PINNED |
| 53 | a written file stores it as `enabled`=`no` with reason `UNVERIFIED: probe panicked` | tests/completeness.rs::a_panicking_probe_is_unverified_and_the_run_goes_on (`text.contains("UNVERIFIED: probe panicked")`, count 1) | PARTIAL (`enabled=no` not asserted) |
| 53 | it reads back as unverified | tests/completeness.rs::a_panicking_probe_is_unverified_and_the_run_goes_on (`parse(&write(&m)).unwrap().matrix == m`) | PINNED |
| 53 | its panic message still prints to stderr | none | UNTESTED |
| 53 | `check` of that file against a fresh run that panicked the same way is ok | tests/completeness.rs::a_panicking_probe_is_unverified_and_the_run_goes_on (`check(&text,&fresh,&ctx).is_ok()`); tests/completeness.rs::a_panic_on_one_side_of_check_is_a_difference_not_a_pass (controls) | PINNED |
| 55 | `Matrix::rows()` returns `&[Row]` | README doctest B3 | PINNED-BY-COMPILE |
| 55 | each `Row` field is public (read back) | README doctest B3 | PINNED |
| 69 | `Config::new().with("mode","fast")` returns `Result<Config, ConfigError>` | README doctest B4; src/config.rs unit test `with_never_builds_a_config_that_cannot_be_read_back` (`Err(ConfigError::Unwritable(..))`) | PINNED |
| 69 | `get("mode")` returns `Option<&str>`; `is_empty()` | README doctest B4 | PINNED |
| 69 | prints sorted by key as `key=value` pairs joined by `;` | README doctest B4 (`"arch=x86_64;mode=fast"`); src/config.rs unit test `round_trips_and_sorts` | PINNED |
| 69 | `iter()` lists `(key, value)` pairs of `&str` in that sorted order | src/config.rs unit tests `iter_yields_pairs_sorted_by_key`, `iter_is_in_display_order`; README doctest B4 | PINNED |
| 69 | each key once; `with` replaces a value | src/config.rs unit test `a_key_is_yielded_once_with_its_latest_value` | PINNED |
| 69 | `parse` rejects a repeated key | src/config.rs unit tests `a_key_is_yielded_once_with_its_latest_value`, `rejects_malformed_pieces` (`ConfigError::DuplicateKey`); tests/mutation_kills.rs::error_messages_say_what_went_wrong | PINNED |
| 69 | an empty config yields nothing | src/config.rs unit test `iter_of_an_empty_config_yields_nothing`; README doctest B4 | PINNED |
| 69 | a value may contain `=` | src/config.rs unit test `an_equals_sign_in_a_value_round_trips_and_a_semicolon_is_refused`; tests/completeness.rs::facts_that_cannot_be_written_are_refused_not_changed | PINNED |
| 69 | `;`, tab or line break in a value, or an empty key / key holding `=`, `;`, tab, line break: `with` returns `Err(ConfigError::Unwritable(..))` | src/config.rs unit test `with_never_builds_a_config_that_cannot_be_read_back`; tests/completeness.rs::facts_that_cannot_be_written_are_refused_not_changed | PARTIAL (the `Unwritable` variant is asserted only for `"a=x;y"` and `""=x`; the other cases assert only `is_err()`) |
| 69 | every config built with `new` and `with` reads back as itself through `Config::parse` | tests/roundtrip_sweep.rs::a_config_built_with_the_checked_with_always_reads_back; src/config.rs unit test `with_never_builds_a_config_that_cannot_be_read_back`; README doctest B4 | PINNED |
| 69 | `CapabilityId` and `Config` implement `Display` (`to_string()`) | README doctest B3 (`subject.to_string()`), B4 (`config.to_string()`) | PINNED |
| 69 | builders chain by value; `with` takes the config and returns a new one | README doctest B4 | PINNED-BY-COMPILE |
| 69 | `Row::capability(..)` returns a `Row`; `.config(Config)` and `.evidence(Evidence)` take and return it; so does `Evidence::probe(..).at(secs)` | tests/completeness.rs::facts_that_cannot_be_written_are_refused_not_changed; README doctest B2 | PINNED-BY-COMPILE |
| 86 | in a written file `probed_at` is present when any row has a value | tests/file.rs::rule4_check_fails_on_a_flipped_cell_and_ignores_only_probed_at (`write(&later) != text`) | PARTIAL (no assertion on header text) |
| 86 | a row without one has an empty cell there | none asserts the cell text (round-trip sweep rows carry no `probed_at`) | UNTESTED |
| 88 | a state is `State::Yes`, `State::No(Reason)` or `State::Unverified(Why)` | tests/file.rs::every_state_round_trips; tests/engine.rs | PINNED-BY-COMPILE |
| 88 | a `Reason` is `Missing`, `Wrong` or `Other(String)` | tests/file.rs::every_state_round_trips | PINNED-BY-COMPILE |
| 88 | prints as `no (missing)` or `no (timed out)` | README doctest B5 | PINNED |
| 97 | times are whole seconds since 1970-01-01 UTC, written `YYYY-MM-DDTHH:MM:SSZ` | src/time.rs unit test `known_instants` (`format(0)`, `format(1_700_000_000)`); tests/file.rs::optional_and_unknown_columns_are_read_by_name_and_kept (`parse` of `2023-11-14T22:13:20Z` is 1_700_000_000) | PINNED |
| 97 | `1_000` is written `1970-01-01T00:16:40Z` | none asserts `format(1_000)` | UNTESTED |
| 97 | `Context::new(now, ..)`, `Evidence::at(secs)` and the `probed_at` column all use whole seconds | tests/completeness.rs::rows_age_only_when_a_window_is_set_and_now_zero_does_not_stop_it | PARTIAL (the unit of `now` and `at` is exercised by the age arithmetic; `probed_at` column unit only via the round trip) |
| 99 | `Need::new(required)`: all must be `yes` | tests/engine.rs::a_preferred_capability_never_excludes (control: required `nice` excludes) | PINNED |
| 99 | `.prefer(preferred)` orders qualifying providers, most important first | tests/engine.rs::rule3_order_of_preference_decides_and_explanations_name_the_need; README doctest B6 | PINNED |
| 99 | `.prefer` never excludes a provider | tests/engine.rs::a_preferred_capability_never_excludes | PINNED |
| 99 | `satisfying()` lists qualifying providers best first | README doctest B6; tests/engine.rs::rule3_* | PINNED |
| 99 | `check(name)` explains a rejected provider | README doctest B1; tests/readability.rs::a_no_row_rejection_says_where_rows_do_exist; tests/engine.rs::there_is_no_closest_match | PINNED |
| 126 | `parse` reads the file back | README doctest B7; tests/file.rs::antspawns_checked_in_file_parses_and_rewrites_byte_for_byte | PINNED |
| 126 | `entries()` is a slice of every provider, qualifying ones first | tests/engine.rs::consumers_reorder_satisfiers_with_their_own_tie_break (`names(&e) == ["a","b","c"]`, c rejected last); tests/engine.rs::antspawn_shape_ranks_every_launcher_with_unmet | PINNED |
| 126 | `rejected()` and `satisfying()` are iterators over the same `Entry` values | tests/readability.rs::rejected_is_exactly_what_satisfying_leaves_out | PINNED |
| 126 | so `.count()`, not `.len()` | none (compile-time claim; no test applies `.count()` to them) | UNTESTED |
| 126 | each `Entry` has `provider` (`String`), `satisfies` (`bool`), `outcomes` | README doctest B7 (`e.satisfies`, `e.provider`); tests/readability.rs (`e.provider.clone()`) | PINNED-BY-COMPILE |
| 126 | `explain()` gives one line per outcome as a `Vec<String>` | tests/readability.rs::a_no_row_rejection_says_where_rows_do_exist (`eval.explain("m")` equals a one-element array) | PARTIAL (only single-outcome needs; the `Vec<String>` type is by compile) |
| 126 | a line is `id: state` | tests/readability.rs::a_no_row_rejection_says_where_rows_do_exist (`"kv.get: unverified (no row) [..]"`) | PINNED |
| 126 | then ` [inherited]` for an inherited row | tests/engine.rs::rule5_other_environment_needs_an_inherited_mark_and_consent (`.contains("[inherited]")`) | PARTIAL (position relative to evidence and hint not asserted) |
| 126 | then the evidence in parentheses if any | tests/engine.rs::rule3_order_of_preference_decides_and_explanations_name_the_need (`"small: yes (probe p)"`) | PARTIAL (`, at <secs>` and `tool_version` forms untested; example `kv.ttl: yes (probe kv::kv.ttl, at 1700000000)` not asserted) |
| 126 | then a bracketed hint when recorded under another version or config | tests/readability.rs::a_no_row_rejection_says_where_rows_do_exist | PARTIAL (hint asserted only on a row without evidence or `[inherited]`; order among the three untested) |
| 126 | a `no row` rejection says when that capability is recorded for the same backend under another version or config | tests/readability.rs::a_no_row_rejection_says_where_rows_do_exist (hint text, config-only mismatch, two controls with no hint) | PINNED |
| 155 | `Provider::id()` is a `&str` | tests/mutation_kills.rs (`p.id() == self.0`); README doctest B8 | PINNED-BY-COMPILE |
| 155 | `generate` runs the `Prober` (one check per provider and capability) | tests/file.rs::rule1_generate_never_says_yes_without_a_probe_that_named_itself; tests/completeness.rs::a_panicking_probe_is_unverified_and_the_run_goes_on | PARTIAL (no test asserts that exactly one probe call is made per pair) |
| 155 | `write` makes the file | tests/file.rs::rule4_generate_write_parse_write_is_byte_identical_and_check_passes | PINNED |
| 155 | `check` compares a committed file with a fresh run | README doctest B8; tests/file.rs::rule4_check_fails_on_a_flipped_cell_and_ignores_only_probed_at | PINNED |
| 197 | `now` is a `Timestamp`, which is `i64` | tests/file.rs (`fn ctx(now: i64)` passed to `Context::new`); `capant::Timestamp` is a `pub use` in src/lib.rs | PINNED-BY-COMPILE |
| 198 | min Rust version is `rust-version` in Cargo.toml (1.88); edition 2024 | Cargo.toml lines 4-5 only; no test | UNTESTED |
| 199 | a `Config` is a map of text keys to text values | README doctest B4 | PINNED |
| 199 | put a `Config` on a `Surface` (third argument of `Surface::new`) or on a row with `Row::capability(..).config(c)` | tests/engine.rs::rows_match_exact_version_and_config_facts; tests/readability.rs::a_no_row_rejection_says_where_rows_do_exist | PINNED |
| 199 | a backend's version is the second argument of `Surface::new` and the third of `Row::capability` | tests/engine.rs::rows_match_exact_version_and_config_facts; tests/readability.rs::a_no_row_rejection_says_where_rows_do_exist (version mismatch gives no row) | PINNED |
| 200 | `capant::time::parse("2026-01-02T03:04:05Z")` gives a `Timestamp`, `None` for any other form | src/time.rs unit tests `known_instants`, `rejects_everything_but_the_one_form`, `each_fixed_position_is_checked_on_its_own` | PINNED |
| 200 | `capant::time::format` goes the other way | src/time.rs unit test `round_trips_across_centuries_and_leap_rules` | PINNED |
| 201 | a panicking probe is recorded `unverified (probe panicked)` and `generate` carries on | tests/completeness.rs::a_panicking_probe_is_unverified_and_the_run_goes_on (second row is `Yes`) | PINNED |
| 201 | the panic's own message still goes to standard error | none | UNTESTED |
| 201 | `report.stale` is a `Vec<String>`, one line per stale row, `<capability> on <backend>` | tests/readability.rs::a_report_names_each_failing_field_and_the_direction (`"stale (committed yes): kv.get on a"`); tests/file.rs::check_fails_on_duplicates_and_on_stale_yes_rows | PARTIAL (one stale row only; `Vec<String>` by compile) |
| 202 | `Matrix`, `Row` are `Debug`, `Clone`, `PartialEq` (matrices compare with `==`) | tests/file.rs (`m.matrix == ..`, `.clone()`); tests/completeness.rs | PINNED-BY-COMPILE |
| 202 | `Report` is `Debug`, `Clone`, `PartialEq` | tests/file.rs::carried_rows_are_listed_but_a_tampered_one_does_not_fail_check (`{report:?}`) | PARTIAL (Clone and PartialEq of `Report` unused) |
| 202 | every field of a `Report` prints with `{:?}` | none prints each field with `{:?}` (the derive covers it by compile only) | PARTIAL |
| 202 | `ConfigError`, `ParseError`, `IdError` and the errors `evaluate` and `check(name)` return implement `Display` | tests/mutation_kills.rs::error_messages_say_what_went_wrong; tests/readability.rs::a_no_row_rejection_says_where_rows_do_exist | PINNED |
| 202 | the same errors implement `std::error::Error` | impls exist in src (config.rs:32, id.rs:34, file.rs:133, engine.rs:483, :495) but no test uses them as `dyn Error` | UNTESTED |
| 202 | `Row` field types: subject_kind `String`, backend `String`, version `String`, config `Config`, metadata `Config`, extra `BTreeMap<String,String>` | tests/completeness.rs (`subject_kind = "#x".into()`); tests/file.rs (`r.extra.get("from").map(String::as_str)`); tests/roundtrip_sweep.rs | PINNED-BY-COMPILE |
| 202 | `Entry::outcomes` is a `Vec<NeedOutcome>` | tests/readability.rs (`entries()[0].outcomes[0].elsewhere`) | PINNED-BY-COMPILE |
| 202 | outcomes are required first (need order), then preferred | tests/engine.rs::antspawn_shape_ranks_every_launcher_with_unmet (unmet order only) | PARTIAL (no assertion that preferred outcomes follow required ones) |
| 202 | `Timestamp` is exported and is `i64` | src/lib.rs `pub use state::Timestamp`; tests/file.rs `now: i64` | PINNED-BY-COMPILE |
| 202 | a row's `config` is the backend's own settings it holds under | tests/engine.rs::rows_match_exact_version_and_config_facts | PINNED |
| 202 | `Evidence::environment` and `Context::environment` are the machine facts a probe ran in | tests/engine.rs::rule5_other_environment_needs_an_inherited_mark_and_consent; tests/file.rs::rule1_generate_never_says_yes_without_a_probe_that_named_itself (`environment.get("os") == Some("linux")`) | PINNED |
| 202 | `missing` and `unexpected` lines are whole file lines | tests/readability.rs::a_report_names_each_failing_field_and_the_direction (`lines[0].contains("\tb\t")`) | PARTIAL (a tab-separated fragment is checked, not equality with a whole line) |
| 203 | `Matrix::new()` and `matrix.push(row)` (`&mut self`, returns nothing) | README doctest B1; tests/engine.rs::persistant_shape_unmet_lists_every_provider_and_never_a_partial_list (`with_ttl.push(..)`) | PINNED-BY-COMPILE |
| 203 | `Config` is `Clone`; `Config::with` takes the config and returns a `Result` of it | README doctest B4 (`config.clone()`) | PINNED-BY-COMPILE |
| 203 | `generate(&[Provider], &[CapabilityId], &dyn Prober, committed: &Matrix, &Context)` returns a `Matrix` | README doctest B8; tests/file.rs::gen_with | PINNED-BY-COMPILE |
| 203 | pass `&Matrix::new()` for no committed matrix | README doctest B8; tests/file.rs::rule1_generate_never_says_yes_without_a_probe_that_named_itself | PINNED |
| 203 | `check(committed_text: &str, fresh: &Matrix, &ctx)` returns a `Report` | README doctest B8 | PINNED-BY-COMPILE |
| 203 | the `warnings` of `parse` are `Warning` values with no `Display`, so print with `{:?}` | none (no compile-fail test; no test prints a `Warning`) | UNTESTED |
| 203 | a duplicate is two rows with the same kind, subject, backend, version and config | tests/file.rs::duplicate_rows_are_kept_with_a_warning_and_no_wins (identical rows warn, single row does not); tests/hardening.rs::a_million_rows_parse_in_bounded_time_and_a_bad_last_row_is_named (distinct keys give no warning) | PARTIAL (no control that varying only version or only config makes it not a duplicate) |
| 204 | `can_probe` false: `generate` keeps rows from the committed matrix if there is exactly one per capability | tests/mutation_kills.rs::carry_over_needs_each_wanted_capability_exactly_once; tests/file.rs::carry_over_keeps_whole_sound_rows_marked_inherited_and_rebuilds_the_rest | PINNED |
| 204 | and every `yes` names its probe | tests/file.rs::carry_over_keeps_whole_sound_rows_marked_inherited_and_rebuilds_the_rest (the "committed yes without a probe makes the whole set unsound" case) | PINNED |
| 204 | a kept `yes` is marked inherited and is not verified by this run | tests/file.rs::carry_over_keeps_whole_sound_rows_marked_inherited_and_rebuilds_the_rest (`inherited_from == Some(win)`, `probed_at == Some(500)`, no satisfier on Linux); tests/mutation_kills.rs::carry_over_marks_only_yes_rows_and_keeps_an_existing_origin | PINNED |
| 204 | a kept `no` stays a plain `no` and is not inherited | tests/mutation_kills.rs::carry_over_marks_only_yes_rows_and_keeps_an_existing_origin (`inherited_from == None` for the `no` row) | PARTIAL (inherited-ness asserted; that the state stays `no` is not asserted) |
| 204 | otherwise its rows are `unverified (not set up)` | tests/file.rs::carry_over_keeps_whole_sound_rows_marked_inherited_and_rebuilds_the_rest (incomplete, unsound and empty cases) | PINNED |
| 205 | in the file an unverified row has `enabled`=`no` and a `reason` starting `UNVERIFIED:` (or reading `no probe for this capability yet`) | tests/file.rs::antspawns_checked_in_file_parses_and_rewrites_byte_for_byte (fixture holds both forms; `write(parse(text)) == text`); tests/file.rs::every_state_round_trips | PINNED |
| 205 | it reads back as unverified, not as `no` | tests/file.rs::antspawns_checked_in_file_parses_and_rewrites_byte_for_byte (`Unverified(NotSetUp)`, `Unverified(Untested)`) | PINNED |
| 206 | printing a `Report` gives one line per problem, joined by a newline, no trailing one | tests/readability.rs::a_report_names_each_failing_field_and_the_direction (`lines().count()==2`; single-line exact `assert_eq!`) | PARTIAL (the no-trailing-newline claim is shown only by single-line exact equality) |
| 206 | each line starts with the field's name; `ok` when clean | tests/readability.rs::a_report_names_each_failing_field_and_the_direction (`"ok"`, `missing`, `unexpected`, `reordered`, `parse_error`, `warnings`, `stale` prefixes) | PINNED |
| 206 | a matrix whose rows are all `unverified (not set up)` also passes `check` | none (no test checks an all-not-set-up matrix against a fresh run) | UNTESTED |
| 206 | `parse_error` and `warnings` are about the committed file | tests/readability.rs::a_report_names_each_failing_field_and_the_direction (`"parse_error (committed file refused)"`, `"warnings (committed file): line 3: duplicate row"`) | PINNED |
| 206 | `missing` = in the fresh run but not the committed file; `unexpected` = the reverse | tests/readability.rs::a_report_names_each_failing_field_and_the_direction; tests/file.rs::rule4_check_fails_on_a_flipped_cell_and_ignores_only_probed_at | PINNED |
| 206 | `reordered` is the same lines in another order | tests/readability.rs::a_report_names_each_failing_field_and_the_direction; tests/file.rs::rule4_check_fails_on_a_flipped_cell_and_ignores_only_probed_at (`report.reordered && missing.is_empty() && unexpected.is_empty()`) | PINNED |
| 206 | `stale` is committed `yes` rows that are too old | tests/file.rs::check_fails_on_duplicates_and_on_stale_yes_rows (window control); tests/readability.rs::a_report_names_each_failing_field_and_the_direction | PINNED |
| 206 | `carried` is inherited rows, for review only: never a failure | tests/file.rs::carried_rows_are_listed_but_a_tampered_one_does_not_fail_check (`is_ok()` with non-empty `carried`) | PINNED |
| 206 | `carried` is not printed | none (the test reads `report.carried` and never checks `Display`) | UNTESTED |
| 206 | `probed_at` is not compared between file and fresh run | tests/file.rs::rule4_check_fails_on_a_flipped_cell_and_ignores_only_probed_at; tests/ci_check.rs::committed_matrix_passes_and_only_probed_at_may_differ | PINNED |
| 206 | `stale` is judged separately, from the file's own `probed_at` | tests/file.rs::check_fails_on_duplicates_and_on_stale_yes_rows | PARTIAL (file and fresh run carry the same `probed_at` there, so a mutant reading the fresh run's value would also pass) |
| 206 | failing the job is yours: exit non-zero when `!report.is_ok()` | tests/ci_check.rs::a_row_removed_from_the_file_fails, ::a_cell_flipped_in_the_file_fails (the shipped `examples/capant_check` follows the instruction literally, and these tests run it and assert exit 1 when `!is_ok()` and exit 0 when ok; no break of the example's exit line was run) | PINNED (known-bad run) |
| 206 | `Display`, `rejected()` and the version/config hint arrived in 0.1.18 | none | UNTESTED |
| 208 | the matrix file is tab-separated text: a header line, then one row per provider and capability, in the order given to `generate` | tests/completeness.rs::a_panicking_probe_is_unverified_and_the_run_goes_on (capability order, one provider); tests/file.rs::rule4_check_fails_on_a_flipped_cell_and_ignores_only_probed_at (row order matters: `reordered`) | PARTIAL (provider order across several providers not asserted) |
| 208 | the nine columns `subject_kind subject backend version config enabled reason metadata note` | tests/file.rs::antspawns_checked_in_file_parses_and_rewrites_byte_for_byte (byte-identical rewrite); tests/file.rs::malformed_files_are_errors_not_silence (`MissingColumn("subject_kind")`) | PINNED |
| 208 | `probed_at`, `tool_version`, `environment`, `inherited_from` are optional | tests/file.rs::optional_and_unknown_columns_are_read_by_name_and_kept | PINNED |
| 208 | `probed_at` is written as `YYYY-MM-DDTHH:MM:SSZ`, UTC | src/time.rs unit test `known_instants` (the function `write` calls, src/file.rs:416); tests/file.rs::optional_and_unknown_columns_are_read_by_name_and_kept (reads that form) | PARTIAL (no test reads the written text of the column) |
| 208 | `generate` sets `probed_at` to the `Context`'s time where the probe left it empty | tests/file.rs::rule1_generate_never_says_yes_without_a_probe_that_named_itself (`probed_at == Some(100)`) | PARTIAL (the case where the probe already set a time and is kept is not tested) |
| 208 | `write` adds a column only when some row has a value for it | none asserts an absent optional column in the written header | UNTESTED |
| 208 | unknown columns are kept | tests/file.rs::optional_and_unknown_columns_are_read_by_name_and_kept (`extra["from"]` survives `write`/`parse`) | PINNED |
| 208 | `generate` returns a `Matrix`, `write` turns it into text, `check` takes the committed text, a fresh `Matrix` and the `Context` | README doctest B8 | PINNED-BY-COMPILE |
| 208 | the hand-written file (header of nine names, the two example rows) is valid | tests/roundtrip_sweep.rs::the_readmes_hand_written_rows_parse_as_it_says | PINNED |
| 215 | the probe that earns a `yes` goes in `metadata` as `probe=<id>` | tests/roundtrip_sweep.rs::the_readmes_hand_written_rows_parse_as_it_says (`probe == Some("kv::get")`, no-`probe=` control gives `None`) | PINNED |
| 215 | without it the row reads back as `unverified (no evidence)` | tests/roundtrip_sweep.rs (`probe == None` after parse) plus tests/engine.rs::rule1_yes_requires_recorded_evidence (`NoEvidence` for a row with no probe), in separate tests | PARTIAL (no test parses the bare row and resolves it) |
| 215 | `config` and `metadata` are `key=value` pairs joined by `;` (empty means none) | src/config.rs unit test `round_trips_and_sorts` (`Config::parse("") == Config::new()`); tests/file.rs::persistants_checked_in_file_parses_and_round_trips_by_content | PINNED |
| 215 | a `no` row's `reason` is `missing`, `wrong`, or any other text kept as given | tests/file.rs::every_state_round_trips (`Other("job read a host file")`); tests/file.rs::duplicate_rows_are_kept_with_a_warning_and_no_wins (`wrong`); tests/roundtrip_sweep.rs (`missing`) | PINNED |
| 215 | `parse` returns a `Parsed` with `.matrix` and `.warnings` | README doctest B7 | PINNED-BY-COMPILE |
| 217 | `parse` refuses a file with no header | tests/file.rs::malformed_files_are_errors_not_silence (`ParseError::NoHeader`) | PINNED |
| 217 | refuses a missing required column | tests/file.rs::malformed_files_are_errors_not_silence (`MissingColumn("subject_kind")`) | PINNED |
| 217 | refuses a row with the wrong number of fields | tests/file.rs::malformed_files_are_errors_not_silence (`FieldCount { line: 2, want: 9, got: 3 }`) | PINNED |
| 217 | refuses an `enabled` that is not `yes` or `no` | tests/file.rs::malformed_files_are_errors_not_silence (`BadEnabled { line: 2 }`, good-row control) | PINNED |
| 217 | refuses a bad capability id | tests/file.rs::malformed_files_are_errors_not_silence (`BadId { line: 2 }`) | PINNED |
| 217 | with a `ParseError` that names the line | tests/file.rs::malformed_files_are_errors_not_silence (`line: 2` in each row error) | PINNED |
| 219 | `cargo run --example select` shows a whole selection from a matrix file, with the reasons for each rejection | none (examples/select/main.rs has no test; `cargo test` compiles it but asserts nothing on its output) | UNTESTED |
| 221 | `docs/CI-CHECK.md` turns this into a runnable CI check with its GitHub Actions workflow | tests/ci_check.rs::the_doc_embeds_the_workflow_file_verbatim; tests/ci_check.rs::committed_matrix_passes_and_only_probed_at_may_differ | PINNED |
| 223 | `tools/coverage_check.py` tests that every file a built/partial row cites exists at the named commit and at `origin/main` | tools/test_coverage_check.py::test_good_path_passes_at_the_cited_sha_and_main, ::test_file_missing_at_the_cited_sha_but_present_at_main_is_flagged (python, not cargo) | PINNED |
| 223 | `python -m unittest discover -s tools` runs its tests, including a graph with one dead path that must fail | tools/test_coverage_check.py::test_known_bad_dead_path_fails | PINNED |
| 225 | status: early release (0.1.x) | Cargo.toml version 0.1.41 | UNTESTED |
| 225 | the first example works on every 0.1.x release | none | UNTESTED |
| 227 | licensed under MIT OR Apache-2.0 | Cargo.toml `license` only | UNTESTED |

## Counts

Rows: 147. PINNED = 76, PINNED-BY-COMPILE = 26, PARTIAL = 25, UNTESTED = 20 (counted by script over the verdict column).

## UNTESTED clauses

- 26: "any 0.1.18 or later runs this text"
- 53: `Resolved` public fields `inherited`, `evidence`, `elsewhere`
- 53: `Resolved` is `#[non_exhaustive]`
- 53: `Provider` is `Clone`
- 53: the panic message still prints to stderr
- 86: a row without a `probed_at` value has an empty cell
- 97: `1_000` is written `1970-01-01T00:16:40Z`
- 126: iterators, so `.count()` not `.len()`
- 198: min Rust version 1.88 / edition 2024
- 201: the panic's own message still goes to standard error
- 202: error types implement `std::error::Error`
- 203: `Warning` has no `Display`, print with `{:?}`
- 206: all-`unverified (not set up)` matrix also passes `check`
- 206: `carried` is not printed
- 206: `Display`, `rejected()` and the hint arrived in 0.1.18
- 208: `write` adds a column only when some row has a value for it
- 219: `cargo run --example select` output and rejection reasons
- 225: status 0.1.x
- 225: first example works on every 0.1.x release
- 227: licensed MIT OR Apache-2.0

## Follow-up (2026-12-24, after the 20 untested and 25 partial rows)

**The 20 untested rows: 12 now have a test** (`tests/readme_claims.rs`, and a compile-fail doctest in `src/lib.rs`): `Resolved` fields, `Provider: Clone`, the error types implementing `std::error::Error`, `Warning` having no `Display` (a compile-fail block with a control that compiles), `1_000` written as `1970-01-01T00:16:40Z`, a column present only when a row has a value with an empty cell otherwise, `rejected()` and `satisfying()` being iterators, an all-`unverified (not set up)` matrix passing `check`, `carried` neither failing nor printed, and the edition, minimum Rust version and licence matching `Cargo.toml`. Five of those tests were broken by hand (one mutation each) and each failed its test. **8 stay untested:** the 0.1.18 floor and the 0.1.18 arrival of `Display` and `rejected()` (version history, not behaviour), the `0.1.x` status line and "the first example works on every 0.1.x release" (they change with each release), `#[non_exhaustive]` on `Resolved` (it cannot be asserted from outside the crate without a full struct literal), the panic message reaching standard error (no test installs a panic hook to see it), and the `select` example's printed output.

**The 25 partial rows: 20 now have the missing assertion** (`tests/readme_partial.rs` and `tests/readme_claims.rs`): the `probed_at` column text and format, the stale list with several rows and judged from the file's own `probed_at`, `Report` derives and every field printing with `{:?}`, each unwritable `with` case, the panic row stored as `enabled` = `no` with its reason, outcomes required then preferred and one `explain()` line each, a duplicate needing every key part equal, a kept `no` keeping its state, no trailing newline, `generate` keeping a probe's own time and probing each pair once in the order given, and a bare `yes` resolving as `no evidence`. Those ten tests ran green on the real code; only the `generate` stamp was broken by hand (it failed its test), and a mutation of the duplicate key did not compile, so that test has no known-bad run. **5 stay open:** the position of ` [inherited]`, the evidence and the hint relative to each other in an `explain()` line, the evidence form with `at` and `tool_version`, `missing` and `unexpected` being whole file lines (a tab fragment is checked), and "exit non-zero when `!report.is_ok()`" (the shipped example's exit code is tested; the library claim is `is_ok`, which is pinned).

## Close-out (2026-12-24)

- **Clamp:** `time::format` clamping to years 0000 to 9999 has a test now (`tests/readme_closeout.rs`); breaking the upper bound fails it. It was the one survivor of the first sample; the README does not state the range, the test pins the behaviour.
- **Duplicate key:** the break that ignores the version in the duplicate key now compiles, and `a_duplicate_needs_every_key_part_equal` fails on it.
- **The 5 open partial rows:** closed. An `explain()` line is `id: state`, then ` [inherited]`, then the evidence in parentheses in the order `probe`, `tool`, `at`, `env`, `inherited from` (test with the full form and a control). The bracketed hint and the evidence never appear on the same line (the hint is only for a capability with no row, which has no evidence), so their order is not a behaviour. `missing` and `unexpected` are whole file lines with the `probed_at` cell left out because that column is not compared: the README sentence now says so (it did not before), and the test pins both the equality and the qualifier. The exit-code sentence is an instruction to the reader ("failing the job is yours"), not library behaviour; `is_ok` is pinned, the shipped example's exit code is tested in `tests/ci_check.rs`, and no sentence is softened.
- **The 8 untested rows:** 5 now have a test: `Resolved` being `#[non_exhaustive]` (a compile-fail doctest with a control), the panic message reaching the panic hook (two clauses, `tests/panic_message.rs`), the `select` example's printed selection and reasons, and the status line. 2 README sentences were reworded because they could not be tested and could go false: "any 0.1.18 or later runs this text" is gone, and "the first example works on every 0.1.x release" became "the first example is compiled and run by `cargo test`" with the status "early release (before 1.0)". **1 stays untested and is not softened:** the 0.1.18 arrival of `Display`, `rejected()` and the version hint, a statement about published history that `CHANGELOG.md` records and no test in the tree can check.
- **Known-bad runs:** 9 breaks of `src/` and the example, each failed its named test or doctest (clamp, duplicate key, the inherited mark, the evidence label, the evidence order, the missing filter, the example's verdict word, a silent panic hook, `Resolved` losing `non_exhaustive`).
- **Trial 22 t3:** the 0.1.38 README gave no way to put an environment on a row; the unpublished text does (README `Evidence` has an `environment` field; `docs/REFERENCE.md` `Evidence::probe(..).environment(config)`). Trials 20 and 21 ran t3 on that text and it compiled first time.
- **The one untested clause was removed from the README, not softened.** "`Display`, `rejected()` and the version/config hint arrived in 0.1.18" was published history, which no test in the tree can check and which the README should not state (it describes the current version; `CHANGELOG.md` keeps the history). The README sentence is deleted, so no clause is left untested.
- **The one partial clause:** "exit non-zero when `!report.is_ok()`" (README, the paragraph on printing a `Report`). It is an instruction to the reader, not library behaviour: `Report::is_ok` is pinned, and the shipped example's exit code is tested in `tests/ci_check.rs`. No test can pin what a reader's own CI script does, so it stays partial by design.
- **Counts after:** 146 clauses (147 minus the deleted history sentence; the two reworded sentences stand for their new wording). Untested: 0. Partial: 1 (the exit-code instruction). Pinned or pinned by compile: 145. Mutation-proven: the 10 sampled rows (9 failed their test, the tenth is the clamp, now tested) plus the 9 breaks above and the 6 breaks of the first follow-up; the rest are "a named test covers it".
- **Narrow reading check of the README edits after reader 21 (reading only, one Haiku reader, one pass; nothing was run):** it answered the four questions from the text (no version is named for the first example and the check is `cargo test`; the crate is not stable, the status says before 1.0; `missing` and `unexpected` are whole file lines with the `probed_at` cell left out; no version is given for `Display`, `rejected()` or the hint). It found one real defect, fixed: the status line said "the items marked with a version above need that version or later" but no item carries a version mark any more, so the sentence is deleted. Its other points (`Evidence::probe` named as both a field and a constructor, "an exact version" with no number, and the field lists on two lines being incomplete in different ways) are the known field/constructor overlap and wording the README already explains; not changed. The status-line edit made after this check is untrialled.

- **After the rebase onto main (601420e):** the exit-code instruction is now pinned by the shipped example, which follows it literally; `tests/ci_check.rs` runs the example and asserts exit 1 for a removed row, a flipped cell, an unprobed capability and a recorded hole, and exit 0 for the committed matrix. Counts: 146 clauses; 145 pinned or pinned by compile, 1 pinned by the example, known-bad run; 0 partial; 0 untested. In a scratch copy of the committed tree (own target directory), `cargo test --test ci_check` passed 7 of 7 unmodified; after swapping the example's exit lines (exit 1 on ok, exit 0 on a problem) 5 of 7 failed by name (`a_declared_capability_nobody_probes_fails`, `a_row_removed_from_the_file_fails`, `committed_matrix_passes_and_only_probed_at_may_differ`, `a_cell_flipped_in_the_file_fails`, `a_file_that_records_the_hole_still_fails`) and `bad_usage_is_exit_2` and `the_doc_embeds_the_workflow_file_verbatim` still passed, as they should.

## Delta census at `5e50c38` (README as it stands on `why-words-1226`, 2026-12-27)

The clauses the README gained or reworded since the table above (`git diff origin/main -- README.md`, origin/main `9e94575`), each with the test that fails if it is false. Test names were read in the files; the last row was added by this census.

| README clause | test | verdict |
|---|---|---|
| an inherited row is made with `Evidence::probe("p").inherited_from(config)`; `yes` with `inherited` true when `config` holds here or `allow_inherited`, else `unverified (other environment)`; an empty `config` always needs consent | tests/readme_inherited.rs: `a_foreign_origin_is_refused_unless_allowed`, `an_origin_that_holds_here_is_accepted_without_consent`, `an_origin_that_names_nothing_needs_consent` (on #62) | PINNED |
| `with` refuses an unwritable fact; the `ConfigError` text | tests/readme_trial30.rs `the_error_texts_are_the_ones_the_readme_gives`; src/error_table.rs | PINNED |
| a `missing` or `unexpected` line is the row as `write` writes it with no time | tests/readme_missing_line.rs `a_missing_line_is_the_tab_separated_file_line_without_a_probed_at_cell` | PINNED |
| `Warning` implements `Display`; its text equals the `Report` line after its prefix | tests/warning_display.rs `a_warning_displays_as_the_report_line_says`; src/lib.rs doctest `WarningHasNoDisplay` (with a `Row` control) | PINNED |
| `Why` has eight variants with `Display` words | tests/readme_why_words.rs `the_readme_words_for_each_why_are_what_display_prints` | PINNED |
| `Why` is `#[non_exhaustive]` | none before this census; now src/lib.rs doctest `WhyIsNonExhaustive` (a wildcard-free match must fail to compile outside the crate; control with a wildcard compiles) | PINNED (new) |
| `evaluate` returns `Result<Evaluation, DuplicateProvider>`, both exported; `satisfying()` and `rejected()` yield `&Entry` | tests/readme_evaluation.rs `evaluate_returns_the_named_type_and_the_readme_says_so` | PINNED |
| `reordered` prints only when nothing is missing and nothing is unexpected; a duplicated committed row prints `reordered` too | tests/readme_trial30.rs `reordered_prints_only_when_nothing_is_missing_or_unexpected` | PINNED |
| the exact `Report` prefixes and the duplicate key format | tests/readme_report_prefixes.rs `the_readme_prefixes_are_the_ones_report_prints` | PINNED |
| `write` starts with the nine-column header and every line ends with a line feed | tests/readme_write_layout.rs `write_starts_with_the_nine_column_header_and_ends_every_line_with_a_line_feed` | PINNED |
| wrong field count text; every error and warning text in the table | tests/readme_trial30.rs; src/error_table.rs `every_error_and_warning_text_is_a_row_in_the_readme_table` | PINNED |

Counts for the delta: 11 rows, 11 pinned, 1 of them new (`Why` `non_exhaustive`, untested before). Hand-break: removing `#[non_exhaustive]` from `Why` made the compile-fail doctest fail (exit 101, `FAILED`), and restoring it passed (exit 0, 1 passed plus its control). Limits: this covers the README diff against `origin/main`, not a re-read of the 146 clauses of the first table; the table rows were checked against test names, and only the `Why` row was broken by hand. The `satisfying_or_unmet()` signature and "a refused committed file prints only the `parse_error` line" (reader 31 guesses that held) are still untested claims.
