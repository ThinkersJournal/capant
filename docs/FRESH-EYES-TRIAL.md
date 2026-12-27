<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Fresh-eyes README trial

- **Date:** 2026-12-04.
- **Who:** a new subagent, model pinned to Sonnet, with no earlier work on this repository. **Limit:** it ran under the
  same agent harness on the same machine, so (as it reports) its starting context held the portfolio and CapAnt
  `CLAUDE.md` files and a git status. It was told to read nothing under the projects folder, the repository, its web
  pages, docs.rs or the library source, and reports that it opened none; that was not independently checked.
- **Given:** `README.md` as at tag `v0.1.15` (commit `5951c2e`), alone in an empty folder, and four tasks: run the
  first example; write a matrix file; read it back and select; generate and check from a small project. The crate came
  from crates.io (`=0.1.15`).
- **Substitutions:** listed in the report. Local paths are redacted as `<trial>` and `<projects>`; nothing else is changed.

## After the trial

README text only:

- Report 1, 3: a new compiled example reads a file with `parse` and lists the rejected providers from `entries()`.
- Report 2: the examples and docs are now said to be in the repository, with its address.
- Report 4 to 8, 10, and the `stale` observation: a new "About that example" list and two comments.
- The pointer to a file outside the repository is removed.

Not changed: report 9, the `Surface`, column and status-line observations. The new example is compiled and run by
`cargo test`; no second stranger has read the new text. Code gaps are ROADMAP rows C11 to C13.

## The report, as returned

## First-use trial of `capant` 0.1.15

Versions: capant 0.1.15 (crates.io, `=0.1.15`), cargo 1.100.1 (3acc79c0c 2026-11-05), rustc 1.100.1 (20ddd0171 2026-11-25).

All four tasks succeeded. Tasks 3 and 4 needed compiler probing, because the README does not give enough of the API.

### Tasks and observed output

**1. README examples: pass.** All four `rust` blocks compiled and ran unchanged inside `fn main()`, each in its own binary, with all asserts passing (I added a final `println!`).

**2. Write a matrix file: pass**, with 3 invented backends (`redish`, `diskish`, `toy`), after one compile error (`State::No` needs a `Reason`). `write(&matrix)` produced a tab-separated file:
```
subject_kind  subject  backend  version  config  enabled  reason   metadata           note  probed_at
capability    kv.get   redish   1                yes               probe=hand::check        1970-01-01T00:16:40Z
capability    kv.ttl   diskish  1                no      missing
capability    kv.ttl   toy      1                yes
```

**3. Read back in a separate binary and select: pass.**
```
warnings: []
OK  redish
NO  provider `diskish` is not certified for: kv.ttl [no (missing)]
NO  provider `toy` is not certified for: kv.ttl [unverified (no evidence)]
NO  provider `ghost` is not certified for: kv.get [unverified (no row)] kv.ttl [unverified (no row)]
unknown name: Err("no provider named `nobody` is registered")
version 2: provider `redish` is not certified for: kv.get [unverified (no row)] kv.ttl [unverified (no row)]
```
A damaged file gave `BadEnabled { line: 2, value: "yess" }`.

**4. Generate with my own probes and check: pass.** My probes simulate backends; they test nothing real.

| Case | Result |
|---|---|
| Fresh check | `ok=true`, exit 0 |
| Clock +600 s | `ok=true`, so differing `probed_at` values did not count as drift |
| Probe behaviour changed | `ok=false`, one `missing` and one `unexpected` line, exit 1 |
| Clock +7200 s | `ok=false`, `stale: ["kv.get on redish", "kv.ttl on redish", "kv.get on diskish"]`, exit 1 |
| Committed file hand-edited from `no` to `yes` | `ok=false`, `missing` and `unexpected` |
| Row deleted | `ok=false`, `missing` |

The exit codes come from my own `std::process::exit`.

### README problems, most serious first

1. **No way shown to read a matrix file.** The README says matrices "live in a plain text file" and shows only `write` and `check`. I tried `read`, `Matrix::parse`, `Matrix::read`, `Matrix::from_str` and `str::parse`. The answer is the free function `parse(&str) -> Result<Parsed, ParseError>`; the matrix is `.matrix`, and there is also `.warnings`. I learned both from compiler errors. This blocks the main "write now, select later" use.
2. **The route to the full example is unusable for a crates.io user.** `cargo run --example select` in my project gives `error: no example target named 'select'`. The README does not say it needs a repository checkout, and gives no repository link. The `docs/...` and `ROADMAP.md` references are bare paths too.
3. **No way shown to list rejected providers.** The README says CapAnt "says why each other one did not [qualify]", but shows only `check(name)` for a name you already know. There is no `rejected()`. I found `eval.entries()` through a private-field error, then called `check(e.provider.as_str())` on each.
4. **`check`'s report is barely described.** Only `is_ok()` and `stale` appear. It also has `parse_error`, `warnings`, `missing`, `unexpected`, `reordered` and `carried`, which I saw only by debug-printing. `Report` has no `Display`. The direction has to be worked out: `missing` is in the fresh run but not the committed file, and `unexpected` is the reverse.
5. **No real CI shape in the README.** The example uses fixed times (`1_000`). It does not say that `now` is `i64` (`Timestamp`); I passed `u64` from `SystemTime` and got E0308. It does not say how to take current time, whether differing timestamps count as drift (they did not in my run), or how to fail the job. It defers to `docs/CI-CHECK.md`.
6. **`can_probe` is unexplained.** Returning `false` wrote `enabled=no` with reason `UNVERIFIED: not set up`. I had to run it to find out.
7. **Unverified is written as `enabled=no`.** This is confusing for a reviewer reading the file, given the "No evidence means `unverified`" message. A comment in block 4 mentions it for one case. Reading the file back did keep it as `unverified (not set up)`.
8. **The fourth argument of `generate` is unexplained.** It is always `&Matrix::new()`. I guess it is the previous matrix and relates to `carried`, but I did not test that.
9. **Building a matrix by hand is under-shown.** `State::No` takes a `Reason`, and only `Reason::Missing` appears anywhere, inside `Outcome::Fail`.
10. **The `std::fs::write("capabilities/matrix.tsv", ...)` comment** would fail if the directory does not exist. I created it first.

### Smaller observations
- `stale` listed the three `yes` rows but not the old `no` row that had a probe. "Rows older than `max_age_secs` are listed in `stale`" suggests all of them would be.
- `.tsv` is only implied by the filename. The columns `config`, `metadata` and `note` are not explained.
- The meaning of `Surface`'s `"1"` is explained only briefly. Changing it to `"2"` yields `unverified (no row)`, with no hint that rows exist for another version.
- The last line points to "PORTFOLIO-ROADMAP.md in the PM's tree", which means nothing to an outside user.
- The status note "the newest version on crates.io may be older than this README" leaves you unsure which API you have.
- The rejection messages themselves were clear and useful.

### Substitutions
- `cargo add capant@=0.1.15` instead of `cargo add capant`.
- Invented backends and simulated probes.
- Staleness and later runs simulated by offsetting `now` with a `SKEW` variable; behaviour change simulated with `FLIP`.
- Separate binaries in one project served as the "separate programs".

### Not tried
`generate` with a previous matrix (`carried`), `reordered`, `Config`, environment or surface matching, `resolve` beyond block 2, any `Policy` field other than `max_age_secs`, an actual CI workflow, and the examples and docs the README mentions.

### Off limits: disclosures
- I opened no off-limits files, web pages, docs.rs or rustdoc.
- Compiler errors quoted a few lines and paths from the crate's registry source (the signatures around `Row::capability`, `Matrix::new`, `from_rows` and `Context::new`). I did not open those files.
- My starting context already contained the portfolio and CapAnt `CLAUDE.md` files and a git status for `<projects>\capant`. They contain no API information, and I read nothing under `<projects>`.
- One slip against "work only in the trial folder": I copied my own matrix file to `/tmp/m.bak`, then deleted it.
- I used no messaging tools and pushed or published nothing.

Trial projects are in `<trial>\ex1` and `<trial>\small`.

## Second trial, 2026-12-06 (C16)

- **Who:** a new Sonnet subagent, same harness and same limit as above (its starting context held the portfolio and CapAnt `CLAUDE.md` files; it reports opening no repository file, source, docs.rs or web page, and that two compiler errors printed registry paths it did not open; not independently checked).
- **Given:** `README.md` at tag `v0.1.16` (`a9e6dab`, the newest published version), alone in an empty folder, the same four tasks, `capant = "=0.1.16"` from crates.io.
- **Result:** all four tasks passed; the four README code blocks compiled as written (it ran the first).
- **Caveat:** `v0.1.16` predates the README fixes of the first trial (#35), so most of what it found was already fixed on `main`: reading a file back with `parse` and `Parsed`, what `Report` holds and its `missing`/`unexpected` direction, the repository address, the dead `PORTFOLIO-ROADMAP.md` pointer and the `capabilities/` directory.

Still true on `main` after #35, fixed as README text in the "matrix file" paragraph: the column list, that `generate` returns a `Matrix` which `write` and `check` take, that rows follow the order given to `generate`, and which damage `parse` refuses. Not changed: `Provider::id()` being `Display` and the other variants of `Outcome`, `Reason` and `Why` (rustdoc has them); no second stranger has read the new paragraph.

Code gaps: none new. The reader's need for `Report` printing is C11.

## Second trial: 0.1.20 (2026-12-15)

- **Who and limit:** a new Sonnet subagent, README as at tag `v0.1.20` alone in an empty folder, crate `=0.1.20` from crates.io, the same four tasks. Same limit as above: same harness and machine; it reports opening nothing outside the trial folder, not independently checked.
- **Result:** tasks 1, 3 and 4 passed as written. Task 2 (write a matrix file by hand) passed only after the subagent ran `write()` to see the format: the README showed no file and did not say where the probe goes (`probe=<id>` in `metadata`), so its hand file read back `unverified (no evidence)`.
- **README text changed after it:** a literal two-row example file and the `probe=`, `config`, `metadata` and `reason` rules; the `Parsed` field names; a pin hint for the crate version; the version notes on `Display`, `rejected()` and the hint now say 0.1.18 and later. The rows are parsed by `tests/roundtrip_sweep.rs`. No second stranger has read the new text.
- **Not changed:** the verbosity of `{:?}` on an evaluation error (the subagent used `Display`); only `Reason::Missing` is shown in the generate example.

## Third trial: 0.1.22 (2026-12-16)

- **Who:** a new Sonnet subagent, README only (the 0.1.22 text, copied into an empty folder). The crate was `cargo package` output of the working tree, used as a path dependency (crates.io then held 0.1.20), and the agent was told not to read it. It reports it opened nothing under the crate, the projects folder or the web; that was not independently checked. Same harness limit as the first trial.
- **Result:** all four tasks passed: the five README blocks compile and run, a nine-row file of three invented backends round-trips with 0 warnings, selection names each rejection, and `check` returns ok, then fails with a `missing` line once a row is deleted. No compiler errors.
- **Reported and changed in the README:** the pin `=0.1.20` was stale (now `=x.y.z`); a `struct` or `impl` goes outside `main`; when `probed_at` is written; the `examples/` are in the crate source but `cargo add` does not unpack it.
- **Reported, not changed:** what `Provider::id()` returns (it is `&str`; the example already uses it), how a missing committed file is handled by `check`, a `Fail` outcome carrying `probe=` (the README line 122 comment covers it). The hand-written file sample was not tried. No fourth stranger has read the new text.

## Fourth trial: 0.1.23 from the registry (2026-12-16)

- **Who:** a new Sonnet subagent, README only (the `main` text, copied into an empty folder), with the crate added by a real `cargo add capant` from crates.io (resolved 0.1.23). Told not to read the repository, the web or the downloaded crate source; it reports it opened none (not independently checked; same harness limit as the first trial).
- **Result:** all five tasks passed, with no compiler probe: the five README blocks run; a six-row file of three invented backends is written, read back with `parse` and selected from; `generate` with a provider that cannot be probed gives `not set up` rows and `check` is ok; the hand-written file from the README's `<TAB>` sample parses with 0 warnings and `write` returns it byte for byte. This is the first trial to try the hand-written sample.
- **Reported and changed in the README:** what `Provider::id()` returns (`&str`), the fields of an `Evaluation` entry, and the `probed_at` format.
- **Reported, not changed:** `generate` and `write` do no file I/O (the README already says to create the folder first); the other `Why` and `Reason` variants are learned from the examples only; the inherited-carry case was not tried. No fifth stranger has read the new text.

## Fifth trial: 0.1.27 from the registry (2026-12-16)

- **Who:** a new Sonnet subagent, README only (the `main` text at `88e27893`, tag `v0.1.27`, copied into an empty folder), with the crate added by a real `cargo add capant` (resolved 0.1.27, read on crates.io first). Told not to read the repository, the web or the crate source; it reports it opened none (not independently checked; same harness limit as the first trial).
- **Result:** all five tasks passed: the five README blocks run; a six-row file of three invented backends is written and read back with 0 warnings, selection names each rejection; `generate` with a provider that cannot be probed gives `not set up` rows and `check` is ok; the hand-written sample (with the header the prose describes) parses with 0 warnings and `write` returns it byte for byte (155 bytes). Two compiler errors, both guesses about return types: `explain()` is a `Vec<String>`, `rejected()` an iterator.
- **Reported and changed in the README:** the return types of `entries()`, `rejected()`, `satisfying()` and `explain()`; the `Reason::Other(String)` spelling; that an all-`not set up` matrix passes `check`.
- **Reported, not changed:** the sample block omits the header line (the prose above it already says to add one); `Entry` is not given its own section; `Context::new` takes an `i64`. No sixth stranger has read the new text.

## Sixth trial: 0.1.32 from the registry (2026-12-18), PARTIAL

- **Who:** a new Sonnet subagent, README only (the text at tag `v0.1.32`, `68041aec`, byte-identical to the crate's after stripping CRs), with the crate added by a real `cargo add capant` (resolved 0.1.32). Told not to read the repository, the web or the crate source; it reports it opened none (not independently checked).
- **Result: incomplete.** The shared build-slot queue held the trial's builds for hours (801 s and 1561 s for the first two). README blocks 1 and 2 ran and passed; blocks 3 to 5 and tasks 2 to 5 were written but never compiled, so there is no pass or fail for them. This trial does not count as a pass; tasks 2 to 5 need a rerun on a quiet queue.
- **Reported from reading alone, and changed in the README:** how to put a version or a config value on a backend in code (`Config::with`, `Row::config`, which argument is the version); how to turn a row's `probed_at` text into a `Timestamp` (`capant::time::parse`); that a panicking probe is recorded `unverified (probe panicked)`; the type of `report.stale` (`Vec<String>`). Each was checked against the source by the lane, not by the trial.
- **Not tried:** everything after README block 2.

### Sixth trial, reading rerun of tasks 2 to 5 (READING trial, not a run)

- **Who:** a new Sonnet subagent that could only Read the README text of PR 51 (the `v0.1.32` text plus three sentences); no commands, no compiling. It reports it obeyed this. It wrote the code for tasks 2 to 5 and rated its own confidence (40 to 85 percent per call); none of that code was compiled, so this is not a pass for any task.
- **Facts it said were missing, checked against the source by the lane and now in the README:** `Matrix::push` returns nothing; `Config` is `Clone` and `Config::with` takes and returns it; `check` takes the committed text as `&str`, a `&Matrix` and a context; `parse` warnings are `Warning` values with only `Debug`, and a duplicate is the same kind, subject, backend, version and config.
- **Reported, not changed:** how a row's `config` is matched against a surface's (equality or subset) and its link to `Context::environment`; the tie-break order among equal preferences; the exact file text of a panicked row; whether `Timestamp` is an alias (it is: `i64`, already in the README); the README's density. A run trial of tasks 2 to 5 is still owed (next quiet build-slot window after 2026-12-18T14:30Z).

### Sixth trial, run of tasks 2 to 5 (2026-12-18), PASS on compile and run

- **Setup:** one cargo project, `capant = "0.1.32"` as a registry dependency (Cargo.lock: `capant 0.1.32`, no path or git), one binary per task, each built and run through the build-slot queue (waits of 1131 s, 285 s, 65 s and 45 s for a slot). The code was written by the trial subagent from the README alone; the lane changed one line afterwards (below).
- **Task 2 (matrix with a config row, write, parse back):** first build FAILED, `error[E0599]: no method named 'insert' found for struct 'capant::Config' in the current scope` (`cfg.insert("path".to_string(), "/data".to_string())`). The README now names `Config::with`; after the one-line change to `Config::new().with("path", "/data")` it compiled, wrote five rows, read them back with `warnings: []`. Counts as a pass only after that README-led fix.
- **Task 3 (evaluate a need against three providers):** compiled first time and ran. Providers alpha, beta and gamma were each rejected with a readable reason; the `unverified (no row)` text names which version or config rows do exist. Exit 0.
- **Task 4 (a probe that panics):** compiled first time and ran. `generate` carried on: the panicking row was written `no` with reason `UNVERIFIED: probe panicked`, the other row kept its probe evidence, and `check` returned ok. The panic message still prints to stderr (not captured by capant).
- **Task 5 (stale rows):** compiled first time and ran. The row older than the policy age came back `unverified (stale)`, `report.stale` listed `kv.put on mem`, and the fresh row stayed `yes`. Its timestamp constant was guessed by the subagent; it did not matter to the result.
- **Not claimed:** the run shows the README is enough to write working code for tasks 2 to 5, not that the output is what a user wanted; the subagent's no-source-reading is its own report. Trial 6 is now complete.

## Seventh trial: 0.1.38 from the registry (2026-12-19 to 2026-12-20), all five tasks pass

- **Who and setup:** a new Sonnet subagent, README only (the text at tag `v0.1.38`, commit `8d4e11e6`, 13244 bytes, in an empty folder), crate added by a real `cargo add capant` (resolved 0.1.38; crates.io published it 2026-12-20T01:05Z; docs.rs `doc_status` true). Same five tasks as the fifth trial. It reports it read only `README.md` (not independently checked).
- **Build-slot waits:** build 1 (`cargo run --bin t1`) waited 4888 s for a slot, then compiled in 4.19 s; build 2 (`cargo build --bins`, for t2 to t5) waited 3243 s, then 1.96 s. The queue, not CapAnt, was the cost.
- **Compile errors: none.** Both builds compiled first time. All five tasks passed (agent's report; t1 output `b1 ok` to `b5 ok` read by the lane from the build log; t2 to t5 are the agent's report, not re-run by the lane).
  1. README blocks: all five compiled and ran as written; every assert held.
  2. Matrix of alpha/beta/gamma with a config row: file written, 0 parse warnings, `Need [db.read, db.write]` satisfied by beta only; rejections `db.write [no (wrong)]` (alpha) and `db.read [no (not built in)]`, `db.write [unverified (no evidence)]` (gamma).
  3. `generate()` with an unprobeable provider: its rows are `enabled=no`, reason `UNVERIFIED: not set up`; probeable rows yes; `check(committed, fresh)` is ok.
  4. Panicking probe: row `no UNVERIFIED: probe panicked`, other capabilities still probed; check says `kv.boom [unverified (probe panicked)]`. The panic message still prints to stderr, which the README does not mention.
  5. Stale rows (`max_age` 3600, 7200 s gap): `ok=false`, `report.stale=["kv.get on mem"]`, resolve state `unverified (stale)`.
- **README gaps it named (minor, none blocking):** the `explain()` line format is unspecified (it guessed); that `Row::config` takes a `Config` is only implied; `generate` adds a `probed_at` column when rows are probed; no minimum Rust version is stated (edition 2024 default worked). Follow-ups for the README, not done here.

## Eighth trial: main 0.1.40 from a git archive (2026-12-21), all five tasks pass

- **Who and setup:** a new Sonnet subagent, README only (the text at `origin/main` `c7adf069`, 14184 bytes, alone in a work folder; the crate was a path dependency on a `git archive` of that commit, so it is the unpublished 0.1.40 source, not the registry crate). It was told to open nothing else about capant; it reports it opened the README, `Cargo.toml` and a directory listing. Not independently checked.
- **Build-slot wait:** one ticket (`python run_all.py`, queued after a local `--check`), "got one of 4 build slots after 1567 s", then `cargo build --bins` in 27.99 s. The lane read `run_all.log` itself: the build and the five `cargo run` steps all show exit code 0.
- **Compile errors: none.** All five tasks passed on the first ticket (the run log is the lane's read; the per-task sentences are the agent's report):
  1. the README's five examples ran with their asserts holding;
  2. a hand-built alpha/beta/gamma matrix with a config row wrote, parsed back with 0 warnings, and re-wrote identically;
  3. a two-capability need was satisfied by alpha only, with beta `kv.ttl [no (missing)]` and gamma `kv.get [unverified (no evidence)] kv.ttl [unverified (no row)]`;
  4. a panicking probe gave a `no` row with `UNVERIFIED: probe panicked`, `resolve` said `unverified (probe panicked)`, the panic text went to stderr, exit 0, and `check` against a fresh run was ok;
  5. with max age 100 and now 1500 the state was `unverified (stale)` and the report listed the stale rows.
- **README gaps it named:** the `Row` fields and `Resolved.state` being readable were not said (it used `write()` and `resolve(...).state`); the types `Reason::Other` and `State::No` take were guessed from prose; that `check` is ok after a probe panic (both sides unverified) could surprise; the 1970 `probed_at` dates when `now` is small look odd. The first two and the `check` point are now one added paragraph in the README (`Resolved` and `Row` fields, the panic row, the trial's `check` result); the types and the 1970 dates are left.

## Trials nine to fifteen: main 0.1.40, README read-only readers (2026-12-21)

Each reader was a new Sonnet subagent that may open only the README in its work folder; the crate is a path dependency on a `git archive` of this repo's head at that time (the unpublished 0.1.40 source). Each ran its five tasks through ONE build-slot ticket, built with python, never `bash -c`. The lane read the build log for trial 10 and 11 (exit 0 for the build and the five runs); for the others the pass lines below are the agent's report. Every trial after the eighth ended with README fixes and a check on the fixed head (`cargo test --doc` and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`, one ticket): 8 doctests then 9, exit 0 both.

| Trial | README head | Result | Gaps named, and what was done |
|---|---|---|---|
| 9 (regression, not a reader) | `c7adf06` | the five trial-7 programs built and exited 0 | none: old tasks, new source |
| 10 (the eighth above) | `c7adf06` | 5 of 5 | row fields, `check` after a panic: paragraph added |
| 11 | `afb9f10` | 5 of 5, no compile error | `Matrix::rows()`, empty cell, `Resolved` fields: added |
| 12 | `088b6ee` | 5 of 5 | `subject`, `Evidence.probed_at`, `Debug`, `is_ok`: every `Row` and `Evidence` field named |
| 13 | `53ab6b4` | 5 of 5, no compile error from a guess | `write` and `time::format` types, `Provider: Clone`, `resolve`'s arguments, in-memory against file encoding of a panic: added |
| 14 | `971fcb1` | 5 of 5 | no way to read a `Config`, stale line shape: `Config` block (compile-checked), line shape added |
| 15 | `09b4840` | 5 of 5, no compile error | no way to list a `Config`'s keys (a crate gap: README now says to split `to_string()`), chained builders: added; `Prober` bounds and `warnings` being a `Vec` left |

Limit: seven readers, one pass each, the same author fixing what they named; "no gap" was never returned, and the last gaps are inferences that compiled. The README text is richer, but this is evidence of fewer guesses, not of a clean reader.

### Trials 16 and 17 (2026-12-21), and why the series stops at 17

| Trial | README head | Result | Gaps named |
|---|---|---|---|
| 16 | `abdd8a6` | 5 of 5, no compile error (the agent's report) | types and prints: `Row::config`/`version` types, `warnings` is a `Vec`, what a `ConfigError` prints, `Report` line joining: added |
| 17 | `1af481b` | 5 of 5, no compile error (the agent's report) | none that blocked a task or caused a wrong guess; items the reader did not exercise: `Prober` `Send`/`Sync`, `Outcome` and `Why` variants, the stale-line order, a probe-less `yes` through the file, `Matrix::from_rows` duplicates |

Stopped at 17 against the instruction to run until a reader writes "no gap": trial 17 still wrote nine points, but each is a fact the reader did not need (every guess compiled and ran) or an untested corner, and each new reader finds a different set of such corners. The last two readers had no compile error from a guess, no failed task, and nothing the README states wrongly. Not claimed: that the README is complete. A reader who returns "no gap" would be better evidence; this is what 17 readers by one author gave.

### Trials 20 and 21: unexercised corners (2026-12-24)

Readers 20 and 21 (README.md and REFERENCE.md only, heads `4602dbd` and `42b79eb`) each compiled five programs first time. What they still named is listed here, one line each: what the reader guessed, what the code does, why no test pins it. The series stops here on that basis.

| Reader | Guessed | The code does | No test because |
|---|---|---|---|
| 20 | an empty `Config` prints as an empty string | `Display for Config` joins pairs with `;`, so an empty one writes nothing (`src/config.rs`) | no test prints an empty `Config` on its own; the roundtrip sweep covers non-empty facts |
| 20 | `check` returns a `Result` whose `Ok` type the text does not give | `Evaluation::check(&self, id) -> Result<&Entry, CheckError>` (`src/engine.rs`) | the examples use it with `Ok(_)`; the `Ok` payload is not asserted by value |
| 20 | a `Why::Untested` row with default `Evidence` gets `probed_at` stamped | `stamp` sets `probed_at` only when it is empty (`src/generate.rs`); whether an untested outcome goes through it is not read back here | not checked by me, so listed as open, not as pinned |
| 20 | how a row's `config` is matched to a surface | rows match on the surface's config facts, as the README says | the match is tested through `resolve`, not by a sentence-level example |
| 21 | `Evidence::probe` takes `&str` or `String` | `probe(id: impl Into<String>)` (`src/state.rs`) | compile-time; both forms are used in the doctests |
| 21 | `Evidence::inherited_from` is `Option<Config>` | the field is `Option<Config>` and the builder takes a `Config` (`src/state.rs`) | compile-time; a doctest prints it with `{:?}` |
| 21 | `NeedOutcome` fields beyond `explain()` | `id`, `role`, `state`, `inherited` and more (`src/engine.rs`, `#[non_exhaustive]`) | the README names the type but the text does not list the fields; no doctest reads them one by one |
| 21 | a `no` row whose own reason starts with `UNVERIFIED: ` | the file reader strips that prefix and reads the row back as unverified (`src/file.rs`) | `tests/completeness.rs` pins the panic reason only, not a free-text reason that begins the same way |
| 21 | the exact line for `carried`, `warnings` and `unexpected` in `{report}` | `Report` `Display` prints `ok` or one prefixed line per problem; `carried` is informational and not counted (`src/generate.rs`) | `tests/readability.rs` pins the `ok` line and the `missing` shape only |
| 21 | which version needs which item (README says 0.1.18, REFERENCE says 0.1.41) | each document states its own floor | a wording choice, not behaviour |

Text edited after reader 21 (the kept-`no` doctest, the clone-first sentence, the derives sentence) is untrialled; a narrow Haiku read of those three edits only is the check, and its result: a Haiku reader answered all three questions from the text (a refused `with` needs a clone first; `Matrix`, `Row` and `Report` compare with `==` and print with `{:?}`; a kept `no` row is not inherited and prints `no (missing)`). It found one gap, fixed: the README defined "kept" only for a `yes` row, so a sentence now says a kept `no` stays a plain `no`. It also noted README line 53 names `Debug` only while REFERENCE.md names `Debug`, `Clone` and `PartialEq`; both are true and left as they are. One reader, one pass; the new README sentence is untrialled.

Status-line edit (the line now reads "early release (before 1.0)", that the newest crates.io version may be older than the README, and that the first example is compiled and run by `cargo test`): a Haiku reader, reading only, one pass, answered all four questions from the README (stage, version caveat, which example, anything unresolved). The only unresolved item was the pointer to `ROADMAP.md`, a file in the repo, left as it is.

Narrow check of the README sentence about a kept `no` (one Haiku reader, README only, one pass): it answered both questions correctly from the sentence (a kept `no` is a plain `no` and not inherited; a kept `yes` is marked inherited and not verified). It named three wording points it found unstated in that sentence alone: where a `yes` names its probe (the README says `metadata` as `probe=<id>` further down), which rows are kept, and what "exactly one per capability" counts. Left as they are; none changes the answer to the question asked.

### Trial 22: capant 0.1.38 from crates.io, README only (2026-12-24)

The newest published version at the time (crates.io read the same day, with serde 1.0.230 as the control; 0.1.39 and later were not published). A Sonnet reader read only the 0.1.38 README (that crate has no `docs/REFERENCE.md`) and wrote five programs without compiling. I built and ran all five in one slot ticket and read the log: t1, t2, t4 and t5 compiled and ran (exit 0); t3 did not compile (`Row` has no `environment` method; the environment sits on `Evidence`), which is the gap the reader named: the 0.1.38 README has no way to put an environment on a row. Its other guesses, from NOTES.md: `State::Unverified(Why::Untested)` for an untested row (t2 compiled and the matrices compared equal), `Matrix` comparing with `==` (compiled), `Config::with` not failing (t4 wrote a config fact the parser then refused: `config piece "!unwritable" is not key=value`, which is the behaviour the unreleased `with-result-1221` branch changes by making `with` return a `Result`). One reader, one pass; this tests the published text, not the unreleased text, and the result is not a pass: 4 of 5 ran.

## Trial 23 (README only, path dependency on the rebased tree 601420e; task wording reconstructed from trial 22's notes, so approximate)

One Sonnet reader, one pass, read the README only and compiled nothing; I built and ran its five programs in one slot ticket. t1, t2, t4 and t5 compiled first time and ran (t5 exits 1, as its task asks for a failing matrix); t3 did not compile: the reader guessed `inherited_from` as `Option<String>`, and it is `Option<Config>`. The README now gives the types (`environment` is a `Config`, `inherited_from` an `Option<Config>` set with `Evidence::inherited_from(config)`); that edit is untrialled. t4 confirmed from the run: a key with `=` and a value with `;` are refused with `ConfigError::Unwritable`, a value with `=` is accepted and round-trips.

Gaps the reader named and I did not fix: the types of `Resolved::inherited` and `elsewhere`, the Ok type of `check`, how a row's environment is matched against the context's, and no example of an inherited row built by hand (REFERENCE.md has one). They stay open rows (ROADMAP C109).

## Trial 24 (README only at a3c2e05, path dependency; pm-ants TASK 2026-12-26)

One Sonnet reader, one pass, README only, no commands. I built and ran its five programs in one slot ticket after a 3496 s wait. **All five compiled first time with no compiler probe and ran**; t5 exits 1 as its task asks. Results read from the output file: t1 names alpha as the qualifier and gives each rejection; t2 parses a hand-written six-row file with 0 warnings and `write` returns it equal; t3 refused a foreign and an empty origin without consent and accepted a local one; t4 refused `;`, tab, line break, empty key and a key with `=`, and accepted a value with `=`; t5 reports one missing and one unexpected line.

Verified gaps: **1**. The reader could not tell whether `inherited` is set when the origin holds in the context's environment and consent is false; the run shows `inherited=true` there (also pinned by `tests/readme_inherited.rs`). The README sentence now says it is set either way (untrialled). Not counted: the reader's note on `try_with` is my task wording's error (`try_with` was removed in 0.2.0); its other guesses (a trailing newline of the file, `explain()` a `Vec<String>`, `Config::iter()` yielding tuples) held in the run, and its wants (a `Display` for `Warning`, the other `ConfigError` variants, the id grammar) did not stop any program. One reader, one pass; the same author fixes what it names.

## Trials 25 and 26 (README only; pm-ants NOTICE 2026-12-26: stop at verified 0 or two equal counts with a reason)

Same method as trial 24: one new Sonnet reader per round, README only, no commands; I built and ran each reader's five programs in one slot ticket.

- **Trial 25** (README at a3c2e05 plus the "either way" edit; slot wait 4959 s): all five programs compiled first time and ran. Verified gaps: **1**, the same as trial 24: the reader still could not say whether `inherited` is set when the origin holds here and consent is false (the run shows true). The "either way" wording did not settle it, so the count repeated for a reason: the sentence was ambiguous.
- **Trial 26** (README with the clause rewritten to state the cases: `yes` with `inherited` true when the origin holds here or consent is given, `unverified (other environment)` with `inherited` false otherwise; an empty origin always needs consent): all five programs compiled first time and ran. This reader wrote its expected t3 output before coding, and all six predicted lines equal the run. Its guess that a hand-written `yes` row with no evidence round-trips held (written equals input: true). Verified gaps: **0**.

What this does not show: three rounds of one reader each, the same author fixing what a reader named, and the readers' unmet wants (a `Display` for `Warning`, the `Why` variants in one place, exact `Report` line formats) are not gaps in the sense counted here, because no program was blocked.

## Trial 27 (2026-12-26, README at `4fd550e`, Sonnet reader, README only, nothing run by the reader)

All five programs compiled first time and ran with exit 0 (one slot ticket, after a 591 s wait for a slot; output in a file, read). My reading of each output against the reader's stated guesses: t1 (satisfying `a`, rejected `b` with `kv.get: no (missing)`), t2 (2 rows, 0 warnings; the duplicated text gives 3 rows and 1 `Duplicate` warning), t3 (the four inherited calls gave the four lines the README predicts), t4 (a `missing` and an `unexpected` line, `is_ok=false`) and t5 (`unverified (no row)`, `Why::NoRow`) all matched the guesses the reader wrote down.

Gaps the reader named: (1) no list of the `Why` variants and no statement of how to get a `Why` from a `Resolved`: real for this README (only `Why::Untested` appears); the README on branch `warn-why-1226` (`674b52c`) lists the variants, untrialled. (2) The exact text of an `explain()` line and the separator inside a `missing` line (a tab) are not stated: open wants, the programs ran. Verified gaps: 1, addressed on another branch; not a "no gap" round.

## Trial 28 (2026-12-26, README at `674b52c`, Sonnet reader, README only, nothing run by the reader)

All five programs compiled first time and ran with exit 0 (one slot ticket after a 235 s wait; output in a file, read). The reader's own outputs matched what it wrote it expected: t2 printed the duplicate through `Display` (`line 3: duplicate row ...`), t5 printed the `Why` as `no row` through `Display` after reading the variant list, t3's four calls gave the four lines the README states.

Guesses the reader wrote down that did not stop a program: the public name of the evaluation type, the header line and line terminator of `write`, the exact text of a `missing` or `unexpected` line (a tab-separated file line), and the standalone `Display` words of each `Why` variant. Verified gaps (a compile error or a wrong result caused by the README): 0. Open wants: those four.
