# Compatibility and upgrading

## Versions

Before 1.0 the second number is the breaking one: `0.1.x` to `0.2.0` may break, `0.1.x` to `0.1.y` does not break the API or the file format. Depend with `capant = "0.2"`. If crates.io does not list a 0.2 release yet (`cargo search capant`), the newest there is 0.1.38: depend with `capant = "0.1"`, where `Config::with` returns a `Config`. `CHANGELOG.md` marks every break **Breaking**.

A patch release may make a verdict **stricter** when the old one was wrong (for example, a future-dated row no longer counts as fresh). The changelog says so. Re-run your `check` after upgrading.

CI runs `cargo-semver-checks` against the newest release on crates.io, so an API break fails unless the version says it is one.

## Matrix file

The format is read by column name. The nine required columns stay; new columns are optional; unknown columns are kept. A file written by an older release reads in a newer one. Removing or renaming a column, or changing what a cell means, is a breaking release.

## Rust version

The minimum is `rust-version` in `Cargo.toml` (1.88), checked in CI. Raising it is allowed; before 1.0 it is marked **Breaking** in the changelog.

## Dependencies

None, and CI fails if one appears.

## Support

See `SECURITY.md`.

## Upgrading from 0.1 to 0.2

**Breaking (0.2.0): `Config::with` returns a `Result`.** `Config::with(key, value)` returns `Result<Config, ConfigError>`: it refuses an empty key, a key holding `=`, and a key or value holding `;`, a tab or a line break, because `Display` could write such a config and `parse` could not read it back (`ConfigError::Unwritable`, a new variant of a `non_exhaustive` enum). The one-line fix at a call site:

- a fact you control: add `.unwrap()` (or `?`): `Config::new().with("os", "linux").unwrap()`;
- a chain of them: `Config::new().with("os", os).and_then(|c| c.with("arch", arch))`;
- a fold over facts someone typed: `.try_fold(Config::new(), |acc, (k, v)| acc.with(k, v))?`, or skip the refused fact.

`Config::try_with`, which the repository had in 0.1.41, is gone; crates.io never carried it. `Config::iter` (0.1.41) is new for anyone coming from 0.1.38.

Call sites outside this repository that stop compiling, found by searching `origin/main` of every checkout whose `Cargo.toml` names capant (read 2026-12-28): PersistAnt `02c070d`, `crates/persistant-core/src/adapter.rs` (`config_to`) and `src/matrix.rs`; AntSpawn `3f9bdcc`, `src/launcher.rs`. Each failed to compile against 0.2.3, and built once its call sites handled the `Result`.

## Upgrading within 0.1.x

Behaviour changes a consumer can see without an API change (from `CHANGELOG.md` and `ROADMAP.md`; re-run your `check` after each):

- **0.1.15:** `write` marks a row it cannot write faithfully `!unwritable` and `parse` refuses that file; a `probed_at` in the future no longer counts as fresh when `max_age_secs` is set; a probe that panics is recorded `unverified` instead of unwinding out of `generate`; `check` no longer fails on committed rows of other kinds (for example `measurement`).
- **0.1.18:** `Report` implements `Display`; `Evaluation` has an iterator over the providers that do not qualify; a `no row` rejection names rows that exist under another version or config (the message text is longer, so do not match on it).

- **Not covered here:** the exact wording of any message. The API and file format do not break inside a minor line (0.1.x, or 0.2.x); `CHANGELOG.md` is the full list.
