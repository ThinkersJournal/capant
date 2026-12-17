# CapAnt roadmap

Order matters: survey, then design, then code. Every code row ships with a negative control (a test that fails when the behaviour is removed).

R0. Survey: read PersistAnt's registry (providers/open_named), AntSpawn's matrix (matrix/launchers.tsv, src/probes.rs, examples/matrix.rs) and ConfigurAnt's module selection; list what is identical, what differs, and what each cannot express. Deliver docs/SURVEY.md.
R1. Design: docs/DESIGN.md: data model (Capability, Evidence, Provider, Need), ordering and explanation of choices, matrix file format, staleness, `--check`, and the migration path for the three consumers. Test plan with a negative control per rule above.
R2. Core crate `capant` with an in-memory engine and tests.
R3. Matrix file reader/writer and `--check`.
R4. Migrate AntSpawn first (its matrix is the most developed), then PersistAnt, then ConfigurAnt, each as a PR in the consumer's repo, version bumps per portfolio rules.
R5. A `capant check` CI example for consumers (`examples/capant_check`, `docs/CI-CHECK.md`), run as a process in tests, with a fresh-eyes trial.
R6. Adoption review: for PersistAnt, AntSpawn and ConfigurAnt, read each `origin/main` for its own capability code, list what CapAnt would still replace, an order and what is blocked, with options and a recommendation (`docs/ADOPTION.md`). Docs only; each step would be that repo's own PR, decided by its lane.
R7. Stack-gap docs (2026-11-22, pm-ants [TASK]): `docs/AGENT-STACK-GAPS.md` plus scoping notes `SCOPING-D2-VAULT-FILE-TOOLS.md`, `SCOPING-SYNAPSE-EVENTS.md`, `SCOPING-PRESENTS-FIELD.md`, `SCOPING-MODEL-SIDE-CACHE.md` and the budget-governor review. Docs only, nothing built; each names what blocks it and on whom. The `kv-cache` id is in the graph and Fuel confirmed it `partial` (2026-11-23, fuel f747717f4, `cargo test -p fuel-kv-pool` 42 passed). The PM accepted the `presents` definition (2026-11-23) and it is built in the graph tool; open: the ollama/lightbulb owners' answers and the D2 provider links.

## Completeness for production use (2026-12-04, pm-ants [TASK] tier0-keep-moving)

Read at `0cde77b` (0.1.14). Rows are taken in order.

- C1. Completeness read (this section). Done.
- C2. (done, #33, 0.1.15) Matrix writer round trip: a config, environment, metadata or probe value holding `;` or a tab, and a `subject_kind` starting `#`, can make `write` produce a file that is refused, reads back different, or drops the row. Done by marking: `write` returns no error, it writes `!unwritable` and `parse` refuses the file.
- C3. (done, #33, 0.1.15) Freshness: with `max_age_secs` set, a `probed_at` in the future must not count as fresh.
- C4. (done, #33, 0.1.15) A panicking probe becomes `Unverified`, as `docs/DESIGN.md` section 5 says; today it unwinds out of `generate`. Timeouts stay the prober's job; say so.
- C5. (done, #33, 0.1.15) `check` on a file with non-`capability` rows (the reader keeps them) must not fail it as unexpected; test first.
- C6. (done, #33, 0.1.15) Docs that are wrong: `docs/CI-CHECK.md` says `capant = "0.0"`; `docs/DESIGN.md` still says nothing is implemented and names signatures that differ from the crate (`check` error type, `generate` result).
- C7. (done, #33, 0.1.15) Threat note for the matrix file: what is trusted (hand-edited and carried rows, `inherited`, environment facts) and what the engine never does.
- C8. (done: #33, 0.1.15; `cargo-semver-checks` job added after it) Upgrade path: compatibility policy for the API, the matrix format and the MSRV; `cargo-semver-checks` and an MSRV (1.88) job in CI; the dependency-free claim asserted in CI (`docs/DESIGN.md` section 9).
- C9. (done, #33, 0.1.15) A runnable selection example (needs, preferences, rejection reasons, loading a matrix file, handling `ParseError`).
- C10. (done) 0.1.15 published 2026-12-04, tag `v0.1.15` on `5951c2ec`.

## From the fresh-eyes README trial (`docs/FRESH-EYES-TRIAL.md`, 2026-12-04)

README gaps were fixed as text. These need code, each with a negative control, by 2027-01-15.

- C11. (done, released in 0.1.18) `Report` implements `Display`, naming each failing field and the direction of `missing` and `unexpected`.
- C12. (done, released in 0.1.18) `Evaluation` offers an iterator over the providers that do not qualify, beside `satisfying()`.
- C13. (done, released in 0.1.18) A `no row` rejection says when rows for that backend exist under another version or config.

## From pm-ants, 2026-12-06

- C14. (done on branch `feat/c14-c15`) Matrix parser hardening: `tests/hardening.rs` feeds `parse` huge lines, 1M rows, NUL bytes, invalid UTF-8 (stops at the `&str` boundary; the lossy form is handled), CRLF and lone-CR mixes and duplicate keys; each case returns `ParseError` or a legal `Ok`, never panics or hangs, with a control per case. No parser change was needed. Ids have no length cap (a megabyte-long well-formed id is accepted).
- C15. (done on branch `feat/c14-c15`) `docs/ADOPTION.md` refreshed (R6) against `origin/main` of PersistAnt 0.21.1, AntSpawn 0.0.147 and ConfigurAnt 0.10.0: PersistAnt's P-a is done; P-b/P-c and ConfigurAnt's typed `Needs` unchanged.
- C16. (done, released in 0.1.19) Fresh-eyes trial of the newest published version (0.1.16, Sonnet subagent, README only, four tasks): all passed; README gaps fixed as text (matrix-file paragraph); no new code gap (printing a `Report` is C11). `docs/FRESH-EYES-TRIAL.md`.
- C17. (read 2026-12-06, no change made) Dependency and MSRV read: CapAnt has no dependencies and no dev-dependencies, so none is behind. MSRV 1.88 is the project's choice (stable is 1.100.1). Behind: C18, C19.
- C18. (done in #36, head `fa67efa`) `actions/checkout` v4 to v7.0.1 (`3d3c42e5`), all 9 uses in `ci.yml` plus `docs/CI-CHECK.md` and `examples/capant_check/capant-check.yml`; nothing left behind. `cargo-deny-action` v2 and `cargo-semver-checks-action` v2 are on current majors; `dtolnay/rust-toolchain` is pinned to `stable`.
- C19. (done, released in 0.1.19) `portfolio.yml` pin moved from coderipper `467fd259` (0.48.1) to `e2e7fb0adb5f0037c02284f3fa1f2aca683a8fec` (tag `v0.48.19`). `ci.yml` runs on pull requests only, so the new pin is first exercised when this branch's PR opens; the local `coderipper` is 0.48.1, so a local sweep (clean) did not test 0.48.19. The PM allocates the version.
- C20. (done 2026-12-07, pm-ants task) AntSpawn `5e81f71` already uses CapAnt for its whole matrix; one ready patch, not pushed to that repo: `--check` prints `Report` with Display (`.lane-state/capant-C20-antspawn.patch`).
- C21. (done 2026-12-07, no patch) ConfigurAnt `b9bbeec`: its capability selection already reaches `capant::evaluate` through PersistAnt; calling CapAnt directly would lose the registry and durability gate. No CapAnt gap found.
- C22. (done 2026-12-15, pm-ants task) A records file moved out of the public tree; ROADMAP C11-C19 marked released (0.1.21).
- C23. (done 2026-12-15) ADOPTION re-measured at PersistAnt `d21f775`, AntSpawn `88c41c4`, ConfigurAnt `ba37abc`: recommendation unchanged. AGENT-STACK-GAPS refreshed against the graph on disk.
- C24. (done 2026-12-15) Fresh-eyes trial of 0.1.20 (`docs/FRESH-EYES-TRIAL.md`): hand-written file gap found and fixed in the README.
- C25. (done 2026-12-15) Generated round-trip sweep (`tests/roundtrip_sweep.rs`): 2000 plain and 4000 awkward-text matrices; each reads back and rewrites byte for byte, or is marked `!unwritable` and refused. No failure found.
- C26. (done 2026-12-16, pm-ants [TASK] queued-rows) Mutation run of 0.1.22: 431 mutants, 387 caught, 29 unviable, 15 missed; the 15 are killed by new tests (`tests/mutation_kills.rs`, unit tests in `time` and `state`); `cargo mutants --iterate`: 15 caught. `kv-cache` re-read against Fuel `fa883ac3f`: still `partial` (AGENT-STACK-GAPS point 4).
- C27. (done 2026-12-16, pm-ants [TASK] queued-rows) Third fresh-eyes trial, 0.1.22 (`docs/FRESH-EYES-TRIAL.md`): all four tasks passed; four README fixes (stale pin, struct/impl outside `main`, `probed_at`, `examples/` in the crate source). AGENT-STACK-GAPS re-checked against the graph: unchanged.
- C28. (done 2026-12-16, pm-ants [TASK] card-not-ready and capant-published-card-now) Hub card flipped to `ready` after 0.1.23 reached crates.io (max_version 0.1.23 read at 2026-12-16): `install_url`, `install_snippet`, `docs` and an 8-line example excerpt (`examples/select/main.rs` lines 40-47) added, no `status_label` (the hub trial flagged the old not-ready wording as jargon); `tests/card.rs` keeps the range honest and asserts no label. `portfolio.yml` pin moved from coderipper `e2e7fb0a` to `ccde62b97bc98d15a6973d5d475aa9d26563b86a` (tag `v0.52.0`, which peels to that commit).
- C29. (done 2026-12-16, pm-ants [TASK] queued-rows) 0.1.23 checked again: `cargo mutants` at `9cfc387` (0.1.23): 431 mutants, 402 caught, 29 unviable, 0 missed (37 minutes; the run before, at 0.1.22, had 15 missed, killed in 0.1.23). Fourth fresh-eyes trial, from the registry (`cargo add capant` resolved 0.1.23): 5 of 5 tasks passed, including the hand-written file; three README nits fixed (`Provider::id()`, `Entry` fields, `probed_at` format). `docs/FRESH-EYES-TRIAL.md`.
- C30. (done 2026-12-16, pm-ants [TASK] self-contained-card-example) The hub card now shows `examples/card.rs` (lines 2-11, a whole 10-line program: `use`, `fn main`, an `assert` on the result) in place of an excerpt of `examples/select/main.rs`. `tests/card.rs` reads the card's `example_path` and `example_lines` at run time, checks the excerpt starts at `use capant::*;`, holds `fn main`, an `assert` and ends where `main` closes, and runs the file (included as a module). Controls: moving the range off the `use` line fails it; changing the example's asserted provider fails it. `portfolio.yml` pin moved from `ccde62b9` (v0.52.0) to `031706d9787b80650f13dadbf964ebcc1e25aa5a` (tag `v0.52.2`; its reusable workflow pins `CODERIPPER_VERSION` 0.52.0).
- C31. (done 2026-12-16, pm-ants [TASK] audit-rows) The C20 AntSpawn patch (`--check` printing `Report` with `Display`) is obsolete: `git apply --check` fails against antspawn `c5828d02` (0.3.3) and `bf1ac8d` (0.3.4), and `git apply --check -R` succeeds against both (the patched text is already in `examples/matrix.rs`), from AntSpawn's own #140 ("readable matrix report"). No patch to send. C20 stays done.
- C32. (done 2026-12-16, pm-ants [TASK] audit-rows) AGENT-STACK-GAPS "not re-checked" items re-read against crates.io and the repos' `origin/main` (rig 0.47.2 in agent-loop, rmcp 3.15.0, goose-agent alpha.15, budget-governor note unchanged, EditAnt Markdown only). `docs/ADOPTION-PB-PC-NOTE.md`: the cost and exact change for PersistAnt P-b/P-c (design note, no code); finding: CapAnt's id charset accepts `-` and PersistAnt's does not, and `Reason` is not an alias (`Untested` is `State::Unverified`); recommendation unchanged, stop at P-a.
- C33. (done 2026-12-17, pm-ants [TASK] budget-governor-row) Budget-governor row in `docs/AGENT-STACK-GAPS.md` updated to: in-run cap approved (PM 12-17, agent-loop builds slice 1), fleet cap blocked on the Claude Code cost source (AgentLife lane, read-only measurement); cites agent-loop `docs/BUDGET-GOVERNOR.md`. The wording is the PM's, relayed by pm-ants; not re-read at agent-loop or from the PM. Docs only; goes in the next PR window.
- C33. (done 2026-12-16, pm-ants [TASK] row 5, capant-0.1.27-published) Fifth fresh-eyes trial from the registry on 0.1.27 (`cargo add capant`, README only): 5 of 5 pass, 2 compiler errors from guessed return types; README now states the return types of `entries()`, `rejected()`, `satisfying()`, `explain()`, the `Reason::Other(String)` spelling, and that an all-`not set up` matrix passes `check`. Record in `docs/FRESH-EYES-TRIAL.md`.
