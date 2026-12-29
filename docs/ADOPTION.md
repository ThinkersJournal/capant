# Adoption in PersistAnt, AntSpawn and ConfigurAnt (R6)

Docs only. Which of each consumer's own capability code CapAnt could still replace, in what order, and what blocks it. Nothing here edits another repo; each step would be that repo's own PR, and its lane decides.

**Refs read** (`git show origin/main:<path>` after `git fetch`, 2026-10-31): PersistAnt `c4ed00e`, AntSpawn `ecb6f76`, ConfigurAnt `4220fa1`. CapAnt `7639c53` (0.1.1; crates.io latest is 0.1.0). Not read: PersistAnt's `registry`/`Handle` bodies and its CI jobs; ConfigurAnt's `edit.rs`.

## Refresh, 2026-12-28 (re-measure)

Same method (`git fetch`, then `git show` and `git grep` on `origin/main`, no working tree). Refs: PersistAnt `02c070d` (0.30.34), AntSpawn `3f9bdcc` (0.3.18), ConfigurAnt `1c7fcfc` (0.15.9). crates.io capant latest 0.1.38; capant `main` is 0.2.3. Where an older section differs from this one, this one wins.

| Consumer | Now | Change since 2026-12-20 |
|---|---|---|
| PersistAnt | `capant = "0.1.38"` (`Cargo.toml:196`, `persistant-core/Cargo.toml:14`); `Matrix::lookup` still answered by `capant::resolve` (`matrix.rs:136`). `capant::` lines: `adapter.rs` 34, `matrix.rs` 14, `provider.rs` 28, `tests/capant_view.rs` 17 (unchanged). `.lookup(` or `Lookup::` on 118 lines in 15 files. Own `Config`, `CapabilityId`, `Reason`, `Row`, `Matrix`, `Lookup` remain. | Dependency 0.1.27 to 0.1.38. Still P-a only. |
| AntSpawn | `capant = "0.1.38"` (`Cargo.toml:35`); `capant::evaluate` (`src/launcher.rs:169`), `parse` (`src/matrix.rs:28`), `pub use capant::{Matrix, Row}`, `generate`, `write` and `check` in `examples/matrix.rs`; its own `Capability` enum (DESIGN D6). | Dependency 0.1.32 to 0.1.38. Same calls. |
| ConfigurAnt | No `capant` in a `Cargo.toml` or `capant::` in a `.rs`; `Cargo.lock` has 0.1.32 through `persistant`; `Needs` is two `Vec<String>` (`module.rs:29-33`). | Unchanged in kind. |

**Moving to 0.2 takes a source change in two consumers** (`Config::with` returns a `Result`): PersistAnt `adapter.rs` `config_to` and `matrix.rs`, AntSpawn `src/launcher.rs`. See `COMPATIBILITY.md`.

Recommendation unchanged: stop at P-a.

## Refresh, 2026-12-20 (re-measure)

Same method (`git fetch`, then `git show` and `git grep` on `origin/main`, no working tree). Refs: PersistAnt `fe043b0` (0.30.28), AntSpawn `4c0c0ff` (0.3.10), ConfigurAnt `00f03f4` (0.15.1). crates.io capant latest 0.1.38 (read 2026-12-20). Nothing built or run for this section.

| Consumer | Now | Change since 2026-12-19 |
|---|---|---|
| PersistAnt | `capant = "0.1.27"` (`Cargo.toml:196`); `Matrix::lookup` still answered by `capant::resolve` (`crates/persistant-core/src/matrix.rs:136`). `capant::` lines: `adapter.rs` 34, `matrix.rs` 14, `provider.rs` 28, `tests/capant_view.rs` 17 (lines, comments included). | Still P-a only; one patch release (0.30.27 to 0.30.28), dependency unchanged. |
| AntSpawn | `capant = "0.1.32"` (`Cargo.toml:35`); `capant::generate`, `write` and `parse` in `examples/matrix.rs` and `src/matrix.rs`. | The dependency moved 0.1.20 to 0.1.32 (the 2026-12-19 row said 0.1.20). Same calls. |
| ConfigurAnt | No `capant` in a `Cargo.toml`; its CHANGELOG still names capant 0.1.27 (0.14.1) and 0.1.23 (0.14.0). | Same ref as before in kind; the lock file read of 0.1.32 is from the 2026-12-19 section, not re-read here. |

Recommendation unchanged: stop at P-a. Nothing newer than 0.1.32 is taken by any consumer, so the 0.1.33 to 0.1.38 docs-only releases changed no consumer.

## Refresh, 2026-12-19 (re-measure)

Same method (`git fetch`, then `git show` and `git grep` on `origin/main`, no working tree). Refs: PersistAnt `b400a40` (0.30.27), AntSpawn `ffa3a6f` (0.3.9), ConfigurAnt `3b7956b` (0.14.15). CapAnt 0.1.36 on main; crates.io latest 0.1.32 (read 2026-12-19). Where the 2026-12-15 section differs from this one, this one wins. Not read: PersistAnt's `registry` bodies and CI jobs, ConfigurAnt's `edit.rs`, whether `capant_view.rs` still compares every row.

| Consumer | Now | Change since 2026-12-15 |
|---|---|---|
| PersistAnt | `capant = "0.1.27"` (`Cargo.toml:196`, `persistant-core/Cargo.toml:14`). `Matrix::lookup` still answered by `capant::resolve` (`matrix.rs:136`); `capant::` appears in `adapter.rs`, `matrix.rs`, `provider.rs`. | Still P-a only. Dependency moved 0.1.15 to 0.1.27. `.lookup(` or `Lookup::` is on 118 lines in 15 files (was 111 in 15). Own `Config`, `CapabilityId`, `Reason`, `Row`, `Matrix`, `Lookup` remain. |
| AntSpawn | `capant = "0.1.20"` (`Cargo.toml:35`), uses in `src/capability.rs`, `launcher.rs`, `matrix.rs` and `examples/matrix.rs` (`generate`, `write`, `parse`). | Unchanged: still 0.1.20, 12 patch releases behind current main; its own currency matter, not a gap. |
| ConfigurAnt | No `capant` in a `Cargo.toml`; `Cargo.lock` resolves `capant 0.1.32` through `persistant`. `Needs` is a struct with `required` and `order`, both `Vec<String>` (`module.rs:29-34`). Its CHANGELOG 0.14.0 and 0.14.1 name newest capant (0.1.27). | Unchanged in kind: selection reaches `capant::evaluate` through PersistAnt; no direct use. |

Recommendation unchanged: stop at P-a. No CapAnt gap sits behind P-b or P-c, and the footprint grew by 7 lines. Counts are lines, not calls (comments included).

## Refresh, 2026-12-15 (re-measure)

Same method as the section below: `git fetch`, then `git show` and `git grep` on `origin/main`, no working tree. Refs: PersistAnt `d21f775` (0.29.6), AntSpawn `88c41c4` (0.3.0), ConfigurAnt `ba37abc` (0.12.0). CapAnt `5a1d673` (0.1.21; crates.io latest 0.1.20, from `cargo search`). Where the 2026-12-06 section differs from this one, this one wins. Not read: PersistAnt's `registry` bodies and CI jobs, ConfigurAnt's `edit.rs`, whether `capant_view.rs` still compares every row (its line count only).

| Consumer | Now | Change since 2026-12-06 |
|---|---|---|
| PersistAnt | `capant = "0.1.15"` (`Cargo.toml:196`, `persistant-core/Cargo.toml:14`). `Matrix::lookup` is answered by `capant::resolve` (`matrix.rs:136`); `adapter.rs` calls `capant::parse` and `capant::write`. | Still P-a only. Own `Config`, `CapabilityId`, `Reason` (three words, no `Other`), `Row`, `Matrix`, `Lookup` remain. `.lookup(` or `Lookup::` is on 111 lines in 15 files (was 104 in 11); the new files are the `persistant-c`, `-node` and `-python` bindings and `checked_in_matrix_*` per backend. |
| AntSpawn | `capant = "0.1.20"` (`Cargo.toml:35`). `capant::evaluate` in `launcher.rs:169`, `pub use capant::{Matrix, Row}` (`matrix.rs:13`), `capant::generate`/`write`/`check` in `examples/matrix.rs`. | Dependency moved 0.1.15 to 0.1.20. The `Capability` enum is still its own (DESIGN D6). Nothing new to replace. |
| ConfigurAnt | No `capant` in any `Cargo.toml` or `.rs`; `Cargo.lock` has 0.1.16 through `persistant`. `Needs` is still `Vec<String>` (`module.rs:29`). | Unchanged. |

Recommendation unchanged: stop here. P-b and P-c stay a breaking change that waits on PersistAnt's owner, and their footprint grew again (111 lines in 15 files) without any CapAnt gap behind it. PersistAnt is 5 patch releases behind on CapAnt (0.1.15 against 0.1.20); that is its own dependency-currency matter, not a gap.

**Not checked:** that every file in the `.lookup(` count is a call and not a comment (line counts, not call counts).

## Refresh, 2026-12-06 (C15)

Re-read against current `origin/main` after `git fetch` (same method as R6, `git show` and `git grep` on `origin/main`, no working tree): PersistAnt `ea7ae45` (0.21.1; the task named 0.21.0), AntSpawn `620c70a` (0.0.147), ConfigurAnt `a6910d4` (0.10.0). CapAnt `f438cfb` (0.1.17). Where the R6 text below differs from this section, this section wins. Not read: PersistAnt's `registry` bodies and CI jobs, ConfigurAnt's `edit.rs`. Counts below are `git grep` line counts at those refs, not call counts.

**What changed since R6** (R6 read PersistAnt `c4ed00e`, AntSpawn `ecb6f76`, ConfigurAnt `4220fa1`; 94, 90 and 52 commits later):

| Consumer | Change | Effect on this review |
|---|---|---|
| PersistAnt | `82dcaad` (0.13.8, #188): `Matrix::lookup` is answered by `capant::resolve` (`matrix.rs:136`) over `Matrix::to_capant`; `51cc79f` made it honour `os`. Dependency is `capant = "0.1.15"` (`crates/persistant-core/Cargo.toml:14`). | **P-a is done.** The second scan is gone; the R6 recommendation B has been carried out by PersistAnt's lane. |
| AntSpawn | `7b67676` (#132): `capant` 0.1.0 to 0.1.15. Still `capant::evaluate`/`check` in `launcher.rs`, `pub use capant::{Matrix, Row}` in `matrix.rs`, `capant::generate`/`write`/`check` in `examples/matrix.rs`. | No new replaceable code. |
| ConfigurAnt | `persistant` 0.21.0 (#130, BREAKING). Still no `capant` in `Cargo.toml` or any `.rs`; `Cargo.lock` has `capant` 0.1.16 through `persistant`. | Unchanged: nothing of CapAnt's is called. |

**What CapAnt would still replace, now:**

- **AntSpawn: nothing required.** The `Capability` enum (DESIGN D6) and the strictness layer in `matrix.rs` (unknown capability and duplicate row refused on read) are both still there and both still deliberate.
- **PersistAnt: only the duplicate types, P-b and P-c, unchanged in kind.** `persistant-core` still defines its own `Config` (`config.rs:31`), `CapabilityId` (`id.rs:42`), `Reason` (`row.rs:9`, still the three words `missing`/`wrong`/`untested`, no `Other`), `Row` (`row.rs:142`), `Matrix` and `Lookup` (`matrix.rs:35`, `:8`), mapped to CapAnt's by `adapter.rs` and `Matrix::to_capant`. `.lookup(` or `Lookup::` appears on 104 lines in 11 files, up from 80 in 11 at R6 (`matrix.rs` 31, `provider.rs` 13, `persistant-kv/src/conformance.rs` 3, and the tests: `checked_in_matrix_*` 36, `capant_view.rs` 13, `matrix_reader_equivalence.rs` 4, `reexports.rs` 4; `CHANGELOG.md` mentions excluded). The cost of P-c grew with PersistAnt's matrix, not with anything in CapAnt.
- **ConfigurAnt: unchanged.** `Needs { required: Vec<String>, order: Vec<String> }` (`module.rs:29`) is still opaque strings by design.

The cost and the exact change for P-b and P-c, priced at PersistAnt `401605b`, are in `ADOPTION-PB-PC-NOTE.md` (design note, no code); the recommendation below is unchanged.

**Recommendation, revised.** Stop at the current state (R6 option A is now where PersistAnt stands, since B is done). P-b/P-c remain a breaking change for PersistAnt's public API and a reason-vocabulary decision, and wait for PersistAnt's owner to ask; the larger `.lookup(` footprint makes them dearer, not cheaper. ConfigurAnt stays as it is. Nothing is blocked on CapAnt: no gap in 0.1.17 was found that these steps need.

**Not checked:** whether `capant_view.rs` still compares every checked-in matrix row (only its line count was read); crates.io's latest `capant` (the figures above are what the consumers declare).

The sections below are the R6 text of 2026-10-31, kept as written.

## 1. Where each stands

| Consumer | CapAnt dep | Uses it for | Still its own |
|---|---|---|---|
| AntSpawn | `capant = "0.1.0"` | `launcher.rs` `capant::evaluate`/`check` (selection and `open_named`); `matrix.rs` re-exports `capant::{Matrix, Row}`; `examples/matrix.rs` `capant::generate`/`write`/`check` | `Capability` enum (`capability.rs`, by design, DESIGN D6); the probes (`probes.rs`); a strictness layer in `matrix.rs` (unknown capability or duplicate row refused) |
| PersistAnt | `capant = "0.1.0"` (workspace and `persistant-core`) | `provider.rs:340` `capant::evaluate` (selection); `adapter.rs` `capant::parse`/`write` (file reading and writing) | Its own `Row`, `Reason`, `Config`, `CapabilityId`, `Matrix` and `Lookup` types, mapped to CapAnt's by `Matrix::to_capant` and `adapter.rs`; `Matrix::lookup`, still the gate for the conformance suites and the checked-in-matrix tests; `choose.rs` (speed ranking by measurement) |
| ConfigurAnt | none (CapAnt appears only in `Cargo.lock`, through `persistant`) | nothing directly | `Needs { required: Vec<String>, order: Vec<String> }` (`module.rs`); `persistant.rs` parses the strings to PersistAnt's `CapabilityId` and `ProviderNeeds` and calls PersistAnt's registry |

By use, not by mention: AntSpawn and PersistAnt call `evaluate`; ConfigurAnt calls nothing of CapAnt's.

## 2. What CapAnt could still replace

**AntSpawn: nothing required.** The enum stays (DESIGN D6: the engine never holds a closed enum, the consumer holds a constant list). The strictness layer is deliberate: DESIGN section 5 makes duplicate rows a warning that `--check` fails on, and AntSpawn refuses them on read. Leave it.

**PersistAnt: the duplicate types and `Lookup`.** Three separate things, with different cost:

| Step | What changes | Cost and blockers |
|---|---|---|
| P-a | `Matrix::lookup` answers through `capant::resolve` instead of its own scan. The types stay. | Small. `tests/capant_view.rs` already compares the two for every row of the five checked-in matrices, so the equivalence is tested. The `Lookup` result (`On`/`Off(Reason)`/`NoRow`) stays; `Unverified(no row)` maps to `NoRow`. Blocker: none known. |
| P-b | `Reason`, `Config`, `CapabilityId` become aliases of, or wrappers over, CapAnt's. | Breaking for PersistAnt's public API (they are re-exported from `persistant::capability`). Reason differs in kind: PersistAnt has `missing`/`wrong`/`untested` and refuses any other `no` text; CapAnt's `Reason` has `Other(text)` and the `Unverified` family. The id grammar differs too: CapAnt adds `-`, which PersistAnt refuses (`provider.rs:281` relies on PersistAnt's grammar being inside CapAnt's, one way only). The probe key is `test` here and `probe` in CapAnt (`adapter.rs` maps it). Blocker: a PersistAnt decision to take a breaking change. |
| P-c | `Row` and `Matrix` become CapAnt's. | Everything in P-b plus 80 lines naming `.lookup(` or `Lookup::` in 11 files (`matrix.rs` 15, `provider.rs` 13, `persistant-kv/src/conformance.rs` 3, and the tests: `checked_in_matrix_*` 36, `capant_view.rs` 7, `matrix_reader_equivalence.rs` 4, `reexports.rs` 2; `git grep -c` at `c4ed00e`, a line count, not a call count). Blocker: as P-b, and the conformance suites would then depend on CapAnt's types. |

`choose.rs` and `bench` stay in PersistAnt: they rank by measurement, which CapAnt does not model (DESIGN section 8.2).

**ConfigurAnt: typed `Needs`, or nothing.** DESIGN section 8.3 already says no CapAnt dependency is forced. `Needs` is opaque strings by design, and each module defines their meaning; only `persistant.rs` gives them one. A CapAnt dependency would change `Needs` and the `Module` trait, so it is an API change for every module author. A dependency that nothing calls would be dead weight. The PM closed this as "leave to ConfigurAnt's owner" (2026-10-30).

## 3. Order

1. AntSpawn: done (PRs #24, #26, #31, #33 in its repo).
2. PersistAnt P-a: the only step with a tested equivalence and no API change.
3. PersistAnt P-b/P-c: only if PersistAnt's owner wants one set of types.
4. ConfigurAnt: only if its owner wants typed needs.

## 4. Options

| Option | For | Against |
|---|---|---|
| A. Stop at the current state | Selection and file I/O are already CapAnt's in both consumers; no breaking change | PersistAnt keeps a parallel `Lookup` and a conversion layer that must be kept equivalent (`capant_view.rs` guards it) |
| B. A, plus P-a | Removes the second scan; one place decides what a row means | A small PR in PersistAnt; `Lookup` stays as a wrapper |
| C. B, plus P-b/P-c | One set of types | Breaking for PersistAnt's public API, a reason-vocabulary decision, and a larger change than the duplication costs |

**Recommendation: B.** It removes the one real duplication (two implementations of "does this row hold"), has its equivalence test already, and breaks nothing. C waits for PersistAnt's owner to ask for it. ConfigurAnt stays as it is.

## 5. What is blocked

- P-b/P-c: a PersistAnt decision on a breaking release; the reason-vocabulary question (Q3 in `DESIGN.md` decided `NoRow` to `Unverified` wording for the unmet text, not the `Reason` type).
- ConfigurAnt typed `Needs`: its owner, and its #64 ports slice, which is in the gate.
- Nothing is blocked on CapAnt: no gap in 0.1.0 was found that these steps need.
