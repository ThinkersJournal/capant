# Compatibility and upgrading

## Versions

Before 1.0 the second number is the breaking one: `0.1.x` to `0.2.0` may break, `0.1.x` to `0.1.y` does not break the API or the file format. Depend with `capant = "0.1"`. `CHANGELOG.md` marks every break **Breaking**.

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
