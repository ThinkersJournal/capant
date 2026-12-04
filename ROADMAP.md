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
- C2. (built on `lane/completeness-2026-12`) Matrix writer round trip: a config, environment, metadata or probe value holding `;` or a tab, and a `subject_kind` starting `#`, can make `write` produce a file that is refused, reads back different, or drops the row. Refuse or escape them.
- C3. (built on `lane/completeness-2026-12`) Freshness: with `max_age_secs` set, a `probed_at` in the future must not count as fresh.
- C4. (built on `lane/completeness-2026-12`) A panicking probe becomes `Unverified`, as `docs/DESIGN.md` section 5 says; today it unwinds out of `generate`. Timeouts stay the prober's job; say so.
- C5. (built on `lane/completeness-2026-12`) `check` on a file with non-`capability` rows (the reader keeps them) must not fail it as unexpected; test first.
- C6. (built on `lane/completeness-2026-12`) Docs that are wrong: `docs/CI-CHECK.md` says `capant = "0.0"`; `docs/DESIGN.md` still says nothing is implemented and names signatures that differ from the crate (`check` error type, `generate` result).
- C7. (built on `lane/completeness-2026-12`) Threat note for the matrix file: what is trusted (hand-edited and carried rows, `inherited`, environment facts) and what the engine never does.
- C8. (built on `lane/completeness-2026-12` except `cargo-semver-checks`) Upgrade path: compatibility policy for the API, the matrix format and the MSRV; `cargo-semver-checks` and an MSRV (1.88) job in CI; the dependency-free claim asserted in CI (`docs/DESIGN.md` section 9).
- C9. (built on `lane/completeness-2026-12`) A runnable selection example (needs, preferences, rejection reasons, loading a matrix file, handling `ParseError`).
- C10. Publish: crates.io has 0.1.0 while `main` is newer (the PM publishes; request after C2-C6).
