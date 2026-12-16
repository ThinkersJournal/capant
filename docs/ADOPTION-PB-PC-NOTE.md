<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# PersistAnt P-b and P-c: the cost and the exact change (design note, no code)

Written 2026-12-16 for pm-ants' audit row ("write the cost and the exact change, no code"). Nothing here is built or proposed for now. The recommendation in `ADOPTION.md` stands: **stop at P-a**; this note only prices the two steps for the day PersistAnt's owner asks. Read at PersistAnt `origin/main` `401605b` (`crates/persistant-core/Cargo.toml` pins `capant = "0.1.20"`) and CapAnt `f8d74b8` (0.1.25); counts are `git grep` line and file counts over `*.rs` at that ref, which say where a change would land, not whether it compiles. Nothing was built or run.

## What P-b and P-c are (from `ADOPTION.md`)
- **P-b:** PersistAnt's `Config`, `CapabilityId`, `Reason` (and the two error types) become CapAnt's.
- **P-c:** PersistAnt's `Row` and `Matrix` become CapAnt's, on top of P-b.

## The types, side by side (read, not compiled)
| Type | PersistAnt | CapAnt | What a swap changes |
|---|---|---|---|
| `Config` | `new`, `parse`, `with`, `holds_in`, `get`, `Display`; derives `Default, Ord, Hash` | the same five and `Display`, same derives, plus `without` and `is_empty` | A re-export. Nothing PersistAnt has is missing. |
| `ConfigError` | `BadPair(String)`, `DuplicateKey(String)` | the same two | A re-export. |
| `CapabilityId` | `new`, `as_str`, `is_under`, `Display`, `FromStr`; ASCII `a-z 0-9 _ . :` | `new`, `as_str`, `Display`, `FromStr`; ASCII `a-z 0-9 _ . : -` | **Two differences.** CapAnt accepts `-` and PersistAnt rejects it, so the swap widens what PersistAnt reads and writes (an id with `-` is an error today). CapAnt has no `is_under`; in PersistAnt it is defined and tested in `id.rs` and nowhere else (1 file), so it would be dropped or kept as a local function. |
| `IdError` | `Empty`, `BadChar { at }`, `BadDot` | the same three | A re-export. |
| `Reason` | `Missing`, `Wrong`, `Untested`; `Copy`, `Ord`, `Hash` | `Missing`, `Wrong`, `Other(String)`; **not** `Copy` | Not an alias. `Untested` is not a reason in CapAnt: it is `State::Unverified(Why::Untested)`, a different arm of `State`. Anything that copies or orders a `Reason` breaks. |
| `Row` | `enabled: bool`, `reason: Option<Reason>`, `metadata`, `note`, `extra` | `state: State`, `evidence`, `metadata`, `note`, `extra` | The two fields `enabled` and `reason` become one `state`, and `evidence` appears. Every construction and read of a row changes. |

## The exact change
**P-b, part 1 (small).** In `persistant-core`: delete `config.rs` and `id.rs`'s type bodies and write `pub use capant::{Config, ConfigError, CapabilityId, IdError};` in `lib.rs` (lines 31-32 today). Move or drop `is_under`. Decide, with PersistAnt's owner, whether accepting `-` in an id is wanted (one test each way). Cost: two files shrink, one `lib.rs` line pair changes, `CapabilityId` appears on 183 lines in 58 files, but none of those lines should need to change if the re-export keeps the name and the method set.

**P-b, part 2 (the real decision).** `Reason`. Three options, none free:
1. Keep PersistAnt's own `Reason` and convert at the boundary that already exists (`Matrix::to_capant`). No change for callers; two types remain. This is what P-a already does.
2. Make PersistAnt's `Reason` a wrapper over CapAnt's, with `Untested` modelled as `State::Unverified(Why::Untested)`. `Reason::Missing`, `Wrong` or `Untested` appears on 149 lines in 47 files; each would need a look, and `Copy` is lost.
3. Ask CapAnt to add `Untested` to its `Reason` (a non-breaking addition, since `Reason` is `#[non_exhaustive]`). It would still not be `Copy`, and it changes CapAnt's meaning of `No` ("tested, and it does not hold") and is **not recommended**: it blurs the line `State` draws between tested and not tested.

**P-c.** Everything in P-b, plus: `Row` and `Matrix` become CapAnt's (`matrix.rs:35`, `row.rs:142`); `enabled` and `reason` become `state`; `.lookup(` or `Lookup::` appears on 115 lines in 15 files and `persistant_core::(row|matrix|capability)` paths in 24 files. `Lookup` (PersistAnt's result type, re-exported at `lib.rs:33`) would be replaced by CapAnt's `resolve` result. This is a breaking change to `persistant-core`'s public API and so a new minor version for PersistAnt (pre-1.0), plus a decision on `Reason` first.

## Cost, honestly
- Mechanical part (P-b part 1): small, and the only part with no decision attached.
- Decision part (`Reason`, and `-` in ids): not a code cost; it needs PersistAnt's owner.
- P-c: hundreds of touched lines across PersistAnt's tests and gate, for the benefit of one set of types. CapAnt found no gap behind it; PersistAnt already answers `lookup` through `capant::resolve` (P-a).

## Recommendation
Unchanged: stop at P-a. If PersistAnt's owner asks for one set of types, take P-b part 1 first (it is a re-export), settle `-` in ids, and keep `Reason` as PersistAnt's own with conversion at `to_capant` (option 1). Do not start P-c without a stated need.

## Not checked
How PersistAnt's gate or macros use `Reason` by value (the 149-line count is a text match, not a use analysis); whether any PersistAnt consumer outside this checkout uses `is_under` or an id the stricter charset rejects; PersistAnt's own MSRV and release plan.
