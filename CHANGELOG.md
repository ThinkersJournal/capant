# Changelog

## Unreleased (number at the gate; CI only, not breaking)

- CI: the coderipper cargo-deny action and portfolio workflow are pinned at coderipper v0.54.1.

## 0.2.4 - 2026-12-29 (allocated by pm-assist; docs only, not breaking)

- **docs/COMPATIBILITY.md corrected:** it named two outside call sites of `Config::with` that stop compiling under 0.2; AntSpawn has a third. It also has a 0.1 to 0.2 upgrade heading and the 0.2 dependency line, as does docs/CI-CHECK.md.
- Partial-links page (three rows added, 23), agent-stack gap list, adoption re-measure and ROADMAP markers brought up to date.

## 0.2.3 - 2026-12-28 (allocated by pm-assist; additive, not breaking)

- `impl Display for Warning` (the `Report` warnings line text is unchanged). README error and warning table, narrower inherited-row wording, and tests and doctests pinning README claims.

## 0.2.2 - 2026-12-27 (allocated by pm-assist; docs and tests, not breaking)

- docs/REFERENCE.md says when an inherited row counts, pinned by tests/readme_inherited.rs.

## 0.2.1 - 2026-12-25 (allocated by pm-assist; tests and docs, not breaking)

- **README corrected:** an earlier README said that `now = 0` means rows never age; that was wrong. With `max_age_secs` set, `now = 0` ages rows as stale (the fail-safe behaviour), and the README now states this.

## 0.2.0 - 2026-12-24 (allocated by pm-assist; BREAKING)

- **Breaking:** `Config::with` returns a `Result`.

## 0.1.41 - 2026-12-23 (allocated by pm-assist; additive, not breaking)

- Docs, tools and additive `Config::iter` and `Config::try_with`; `docs/REFERENCE.md`.

## 0.1.40 - 2026-12-21 (allocated by pm-assist; docs and tools only, not breaking)

- Docs and tools: graph rows re-read, a partial-links page, and tests for the coverage check.

## 0.1.39 - 2026-12-20 (allocated by pm-assist; docs only, not breaking)

- Docs: README names the explain line shape, the probe-failure line and the minimum Rust version; graph rows re-read.

## 0.1.38 - 2026-12-20 (allocated by pm-assist; docs only, not breaking)

- **Docs:** ROADMAP and the agent-stack gaps record updated.

## 0.1.37 - 2026-12-19 (allocated by pm-assist; docs only, not breaking)

- **Docs:** ROADMAP, ADOPTION and agent-stack gaps updated.

## 0.1.36 - 2026-12-19 (allocated by pm-assist; docs only, not breaking)

- **Docs:** upgrading within 0.1.x; agent-loop items re-read at 2ee48d7.

## 0.1.35 - 2026-12-18 (allocated by pm-assist; docs only, not breaking)

- Docs: the sixth fresh-eyes trial run record (tasks 2 to 5). Docs only.

## 0.1.34 - 2026-12-18 (allocated by pm-assist; docs only, not breaking)

- Docs: the budget-governor row records agent-loop's in-run cap (partial). Docs only.

## 0.1.33 - 2026-12-18 (allocated by pm-assist; docs only, not breaking)

- README: sentences from the sixth fresh-eyes trial, with the trial record in docs/FRESH-EYES-TRIAL.md.

## 0.1.32 - 2026-12-17 (allocated by pm-assist; docs only; not breaking)

- Docs only: ROADMAP C34 and the budget-governor row in docs/AGENT-STACK-GAPS.md; two older changelog lines reworded. No code change.

## 0.1.31 - 2026-12-17 (allocated by pm-assist; CI only)

- CI: the `deny` job's cargo-deny action is repinned to the composite action's fixed defaults (`--all-features`, the Docker action's argument order).

## 0.1.30 - 2026-12-17

- CI: the `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (no Docker Hub pull).

## 0.1.29 - 2026-12-17

- CI: the portfolio workflow is repinned to coderipper v0.52.4.

## 0.1.28 - 2026-12-16

- Docs: README names the return types of `entries()`, `rejected()`, `satisfying()` and `explain()`, the `Reason::Other` variant, and that an all-`not set up` matrix passes `check` (fifth fresh-eyes trial, from the registry, 0.1.27: 5 of 5 pass; ROADMAP C33).

## 0.1.27

- Docs: `docs/ADOPTION-PB-PC-NOTE.md` (cost and exact change for PersistAnt P-b and P-c, no code); AGENT-STACK-GAPS "not re-checked" items re-read; the C20 AntSpawn patch recorded as obsolete (ROADMAP C31, C32).

## 0.1.26

- Hub card shows a self-contained example (`examples/card.rs`, a whole program with an assert); `tests/card.rs` reads the card's range and runs the file. CI: coderipper portfolio workflow repinned to `v0.52.2` (`031706d9`). ROADMAP C30.

## 0.1.25

- Docs: README says what `Provider::id()` returns, the fields of an `Evaluation` entry and the `probed_at` format (fourth fresh-eyes trial, from the registry, 0.1.23: 5 of 5 pass); mutation run of 0.1.23: 0 missed of 431 (ROADMAP C29).

## 0.1.24

- Hub card `easyants-card.toml` is `ready` (install, docs, an 8-line example excerpt; no status label), with `tests/card.rs`. CI: coderipper portfolio workflow repinned to 0.52.0 (`ccde62b9`). ROADMAP C28.

## 0.1.23

- Tests: 15 mutation survivors of 0.1.22 now killed (`tests/mutation_kills.rs`, unit tests in `time` and `state`). Docs: README fixes from the third fresh-eyes trial (0.1.22); kv-cache re-read at Fuel `fa883ac3f` in AGENT-STACK-GAPS; ROADMAP C26, C27.

## 0.1.22

- Tests: generated round-trip sweep (`tests/roundtrip_sweep.rs`). Docs: README gains a hand-written matrix file example and the `probe=` rule (second fresh-eyes trial); ADOPTION and AGENT-STACK-GAPS refreshed.

## 0.1.21

- Docs: a records file moves out of the public tree; ROADMAP C11-C19 marked released.

## 0.1.20

- Docs: ROADMAP records the C20-C21 results.

## 0.1.19

- Tests and docs: `tests/hardening.rs` (7 cases, each with a control, no parser change, C14); ADOPTION refreshed against PersistAnt 0.21.1, AntSpawn 0.0.147, ConfigurAnt 0.10.0 (C15); fresh-eyes trial of published 0.1.16 and a README matrix-file paragraph (C16); CI: portfolio coderipper pin moves to v0.48.19 (C19).

## 0.1.18

- `Report` implements `Display`: one line per failing field, saying which side `missing` and `unexpected` lines are on (C11).
- `Evaluation::rejected()` iterates the providers that do not qualify (C12).
- A `no row` outcome says where that capability is recorded for the same backend under another version or config: new `elsewhere` field on `Resolved` and `NeedOutcome`, shown by `explain` and the `Unmet` and `CheckError` messages (C13).

## 0.1.17

- docs: fresh-eyes README trial record and README gap fixes, including a new compiled example; ROADMAP rows C11-C13. No code behaviour change.

## 0.1.16

- ci: a `semver-checks` job compares the public API with the newest crates.io release; docs updated. No code behaviour change.

## 0.1.15

- fix: `write` no longer produces a file that reads back as something else: a fact map holding `;`, a tab or a line break (or a bad key), and a `subject_kind` starting `#`, are written `!unwritable`, which `parse` refuses.
- fix: with `max_age_secs` set, a `yes` dated more than the window in the future is stale (it counted as fresh forever).
- fix: a panicking probe is recorded `Unverified` (`probe panicked`) and `generate` goes on, as `docs/DESIGN.md` says.
- fix: `check` no longer fails on committed rows of other kinds (`measurement`) when the fresh matrix has none.
- docs and examples: `examples/select`, `docs/COMPATIBILITY.md`, `docs/THREAT-NOTE-MATRIX.md`; `docs/DESIGN.md` says where it differs from the crate.
- ci: an `msrv (1.88)` job, which also fails if a dependency appears.
- docs: `docs/CI-CHECK.md` names `capant = "0.1"`; ROADMAP gains the completeness rows C1-C10.

## 0.1.14

- ci: portfolio.yml pin moved to coderipper 467fd259 (CODERIPPER_VERSION 0.48.1; pm-ants [TASK] 2026-11-25).

## 0.1.13

- docs: `GLOSSARY.md` (DOC-009).
- docs: `docs/THREAT-NOTE-VAULT-TOOL.md`, the ruled boundary for an agent-facing vault tool (CireSnave board 498: A); D2 links to `tool-provider-vault` and `tool-provider-files` recorded in `SCOPING-D2-VAULT-FILE-TOOLS.md` and `AGENT-STACK-GAPS.md`.
- docs: budget-governor review points 2 and 3 closed, point 5 left open (agent-loop 9b82f7a).

## 0.1.12

- ci: portfolio.yml pin moved to coderipper dc45e36 (pm-ants [TASK] 2026-11-24).

## 0.1.11

- docs: ROADMAP R7 records that the `kv-cache` graph id exists and Fuel confirmed it `partial` (2026-11-23); the D2 provider links remain open.
- docs: `docs/SCOPING-PRESENTS-FIELD.md` records the PM's acceptance and the build (`via` and the both-provides-and-presents rule in `tools/capability_graph.py`).

## 0.1.10

- docs: `docs/SCOPING-SYNAPSE-EVENTS.md`, scoping note for events in Synapse (pm-ants [TASK] 2026-11-22); AGENT-STACK-GAPS.md corrected: Synapse has rooms, so it is not point-to-point only. AGENT-STACK-GAPS.md also records capant's review of agent-loop's budget-governor note.
- docs: `docs/SCOPING-PRESENTS-FIELD.md` and `docs/SCOPING-MODEL-SIDE-CACHE.md`, scoping notes for two unowned stack-gap rows; AGENT-STACK-GAPS.md closes points 1 and 4 of the budget-governor review against agent-loop 9b82f7a (pm-ants [TASK] 2026-11-22).

## 0.1.9

- docs: AGENT-STACK-GAPS.md records agent-loop's answers (rig is its dependency; goose-agent, rmcp, codex-rs are not; no budget-governor owner yet).

## 0.1.8

- docs: `docs/AGENT-STACK-GAPS.md`, gap list of AGENT-STACK.md against the capability graph (pm-ants [TASK] 2026-11-21).

## 0.1.7

- docs: README status line no longer says the API may change "before 0.1" (the crate is 0.1.x); now "before 1.0".

## 0.1.6

- test: `Matrix::merge` now has a test (appends in order, keeps conflicting rows, empty merge is a no-op); closes the MOD-011 Info finding. No API change.

## 0.1.5

- ci: the Portfolio job moves to the coderipper 0.47.5 workflow `c72a6e0` (was `30e012b`). No `.coderipper.toml` and no old rule names in this repo, so nothing to migrate.

## 0.1.4

- docs: `docs/ADOPTION-CONFIGURANT.md` marked decided (option A, B already done: ConfigurAnt pins `persistant` 0.17.1, `capant` 0.1.0 transitively, no direct dependency); section 3 pin updated. Read at ConfigurAnt `d016a3d`.
- test: `tests/ci_check.rs` asks `cargo build --example --message-format=json` for the example's path. Cargo 1.100 changed the build-directory layout, so the hard-coded `target/<profile>/examples` path failed on every CI test job (6 of 7 tests, `example not built`), on `main` too.

## 0.1.3

- docs: `docs/ADOPTION-CONFIGURANT.md`: what ConfigurAnt holds of capability and host-fit code and what CapAnt would replace (nothing in its own code); option B, take the `persistant` 0.11.7 -> 0.12.3 bump. Read at ConfigurAnt `59a88db`, PersistAnt `c4ed00e`.

## 0.1.2

- docs: `docs/ADOPTION.md` (ROADMAP R6): what PersistAnt, AntSpawn and ConfigurAnt still hold of their own capability code, what CapAnt could replace, order, options and what is blocked. Read at PersistAnt `c4ed00e`, AntSpawn `ecb6f76`, ConfigurAnt `4220fa1`.

## 0.1.1

- docs: addendum to the private records for 0.1.0 (the source diff since the last review is `#[non_exhaustive]` only).

## 0.1.0

- **Breaking:** `#[non_exhaustive]` on the result types a consumer reads but never builds (`Entry`, `NeedOutcome`, `Evaluation`, `Resolved`, `Unmet`, `ProviderUnmet`, `Choice`, `Parsed`, `Report`) and on the enums `Role` and `Outcome`, so a field or variant can be added later without another break. Struct literals of these types, and exhaustive `match` on `Role`/`Outcome`, need `..`/a wildcard arm. Input types (`Policy`, `Context`, `Surface`, `Need`) are unchanged and still build with `..Default::default()`/`Context::new`.

## 0.0.18

- README: a compiled `Prober` / `generate` / `write` / `check` example, including the stale case and how an untested capability is written (`enabled=no`, reason `no probe for this capability yet`). `docs/CI-CHECK.md` says where the example lives. Found by a fresh-eyes trial of a new consumer using only the docs.

## 0.0.17

- `SECURITY.md`: supported-versions policy (latest line gets fixes; an older line only when the backport is small; no period promised).
- `docs/KISS.md` checked against the KISS spec at `origin/main` d2374d0; `tests/kiss_vector.rs` runs the announce 7.3-0003 worked vector through `evaluate` with negative controls. Q-K3 widened (the target charset allows more than upper case).
- CHANGELOG: 0.0.15 marked as not published (released together with 0.0.16).

## 0.0.16

- `examples/capant_check` and `docs/CI-CHECK.md`: a consumer's `capant check` for CI (a runnable example, a committed matrix, a GitHub Actions workflow). Fails when the file drifts from the probes or a declared capability has no probe. Tested as a process in `tests/ci_check.rs` and by a `capant check` job in `ci.yml`.

## 0.0.15

(not published; released together with 0.0.16)

- README: third example, required vs preferred needs, `satisfying()` order and the rejection text for an unprobed `yes` (from the published-crate fresh-eyes trial). HANDOFF refreshed.

## 0.0.14

- docs: review of the 0.0.x line, with the records kept privately (docs only).

## 0.0.13

- README: second example, a `yes` with no evidence and a stale `yes` are `unverified` (doctest, asserted).

## 0.0.12

- `easyants-card.toml` follows the hub's card format (no `slug`/`order`/`home`; `status = "not-ready"`), which had turned the hub build red.

## 0.0.11

- README: fixes from the first fresh-eyes trial (a passing, near-copy-paste run): where to paste the example, what `Context` and the surface mean, the rejection message shown and asserted, status no longer pins a version.

## 0.0.10

- `docs/KISS.md`: UNVERIFIED note on CapAnt as the matching engine over KISS capabilities (docs only).

## 0.0.9

- README opens with a ten-line hello-world, compiled and run as a doctest (EXPECTATIONS 6.24). Hub card `easyants-card.toml` added.

## 0.0.7

- `Report::carried`: committed rows marked inherited, listed for review and never failing `check` (a carried row is copied from the committed file, so a hand edit of it cannot be detected off the machine that probed it). Ruling: PM, 2026-10-24.

## 0.0.6

- R3: matrix file reader and canonical writer (`parse`, `write`), RFC 3339 `time`, `Prober`, `generate` with carry-over, `check` (ignores only `probed_at`). `Row` gains `metadata` and `extra`. An inherited row whose origin is the current environment counts without consent. Fixtures from AntSpawn and PersistAnt.

## 0.0.5

- R2: core crate: ids, config facts, states with evidence, in-memory matrix, `resolve`, `evaluate`, `Evaluation` (per-consumer projections), tests with a negative control per rule. DESIGN section 3 simplified (no re-ranking of rejected providers) and Q1-Q5 decided.

## 0.0.4

- LICENSE-MIT holder is "The capant contributors" (CireSnave, decision 263, 2026-10-24: "Go with your recommendations.").

## 0.0.3

- R1 design: `docs/DESIGN.md` (data model, one `Evaluation` result type, matrix format, staleness, `--check`, adapters, migration, test plan). No code.

## 0.0.2

- R0 survey: `docs/SURVEY.md` (PersistAnt registry, AntSpawn matrix, ConfigurAnt modules, read at origin/main). No code.

## 0.0.1

- Repository seeded by the PM: CI, deny policy, licences, roadmap and first handoff. No code yet.
