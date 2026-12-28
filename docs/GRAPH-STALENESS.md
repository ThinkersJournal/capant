# Which capability-graph rows have moved under their ref

Read 2026-12-21 from `C:\Projects\CAPABILITY-GRAPH.json` (portfolio-history `5c537a5`) and each project's fetched `origin/main`. For every built or partial link whose text names a commit, the table counts the commits since the newest such commit (`git rev-list --count <sha>..origin/main`, all paths, and again limited to the file the row cites). A zero for the cited file means that file has not changed since the read; it does NOT mean the row's sentences are true, and a non-zero count does not mean they are false. Population ("35 built or partial links" means the links in the graph whose state is `built` or `partial`: 15 built and 20 partial, out of 54 links of every state): 32 of the 35 links name a commit that exists in the project's checkout (the 3 pm-tools links cite absolute paths on disk and are not in git).

| Project | Capability | Row read at | Commits to the cited file since | All commits since |
|---|---|---|---|---|
| unpopped | kernels | `496c192` | 14 | 644 |
| synapse | agent-messaging, tool-providers | `ffe9964` | 11 | 91 |
| auth-framework | auth | `f4c512fd` | 11 | 171 |
| agentlife | agent-lifecycle | `ef9f199` | 7 | 114 |
| releaseant | release-publish | `52e5b94` | 7 | 67 |
| lightbulb | serve-openai-api | `7f58f49` | 6 | 114 |
| webhostant | host-serve | `840836e` | 6 | 56 |
| secretant | secrets | `01586b8` | 5 | 33 |
| alarmant | alert-human | `ba43006` | 5 | 61 |
| synapse | agent-identity-roles | `ffe9964` | 3 | 91 |
| coderipper | static-analysis | `ee8c579` | 3 | 202 |
| overmind | route-models | `2920f08` | 2 | 15 |
| lightbulb | rank-signals | `7f58f49` | 1 | 114 |
| mlmf | model-files | `b022fb6` | 1 | 55 |
| persistant | durable-storage | `e92491b` | 1 | 145 |
| 16 other links | | | 0 | 0 to 220 |

## Three of the rows with the most movement, re-read against `origin/main` today

Existence and the named facts only; nothing built or run.

- **unpopped kernels** (`origin/main` `0eee29da`): `Backend` is at `backend.rs:700` (the row says `:650`), `Compiler` at `jit.rs:271` (held), `impl Backend for CpuC` at `crates/unpopped-cpu-c/src/lib.rs:81` (row `:67`), `cfamily.rs` exists. The row's "1149 `#[test]` lines" is now 3193 `#[test]` attributes by `git grep -c` over `crates/unpopped`; the two counts use different methods, so only the direction is a finding. Verdict: sentences hold, two line numbers and one count have drifted.
- **synapse agent-messaging, tool-providers, agent-identity-roles** (`f9e9a62d`): `Mailbox::ack` is at `src/mailbox.rs:1343` (row `:993`); `src/delivery_ack.rs`, `tests/mailbox.rs`, `tests/mailbox_crash.rs`, `crates/synapsed/tests/api.rs`, `src/roles.rs` (header still describes an increasing epoch and `Superseded`, as the row says: a pass), `crates/synapsed/tests/roles_admin.rs` and `crates/synapse-mcp-server/tests/adapter.rs` all exist. Verdict: held, one line number drifted.
- **auth-framework auth** (`e1700d66`): `src/auth.rs`, `src/api/mfa.rs`, `src/protocols/paseto.rs`, `PROTOCOLS.md` and `src/server/oidc` exist. The row says 135 files under `tests/`; `git ls-tree -r` lists 171 now. Verdict: held, one count drifted.

(Status at the end of the page, counting LINKS, not table rows: 16 links have a changed cited file since their ref, shown as MOVED by `tools/moved_refs.py` when its file count is above 0. All 16 have been re-read: 5 in the section above, 5 in the second batch and 4 in the third batch (14, on 2026-12-21), and 2 on 2026-12-20, namely secretant `secrets` and alarmant `alert-human`, whose results are in this repo's `ROADMAP.md` rows C47 and C51 and in the graph rows' own text. This section was written first.)

## Second batch re-read (2026-12-21; five more moved links)

Against freshly fetched `origin/main`: lightbulb `5788491`, agentlife `2ad94aa`, webhostant `3520251`, releaseant `8960cfb`. Existence and named facts only; nothing built or run.

| Row | Result |
|---|---|
| lightbulb serve-openai-api | Held. The route `"/v1/chat/completions"` is at `src/api/openai/mod.rs:28` (row says `:21`); `chat.rs`, `completions.rs`, `models.rs` and both named test files exist; README line 12 still says "not released and the API is not stable". |
| lightbulb rank-signals | Held. `VotingAggregator` is re-exported at `src/cache/mod.rs:29` (row says `:27`); the grep for veto, tie-break and force in `eviction_policy.rs` still finds nothing. |
| agentlife agent-lifecycle | Held. All five `lane-restart` source files and `tests/cli_basics.rs` exist; `lib.rs:3` still says "Restarts a Claude Code lane session"; the README still says "Status: skeleton", so the row's "stale" remark is still accurate. |
| webhostant host-serve | Held in words (README line 4 still says the real-account tests have not run on the current code; the three source files exist). The test counts differ: the row says conformance 11, host 7, cloudflare 14; `git grep -c '#[test]'` now gives 21, 16 and 28. The row's counting method is not recorded, so only the direction (more tests) is a finding. |
| releaseant release-publish | Held. `plan.rs`, `pipeline.rs`, `ledger.rs` (header: "append-only JSON Lines ledger"), `tag.rs` ("annotated `v<version>`") and `yank.rs` exist, as do `tests/package_table.rs` and `tests/tag_cli.rs`. |

Corrected rows: none. Drifted: 2 line numbers (lightbulb, both rows; the `:28` one was already noted in this repo's `ROADMAP.md` row C53) and one count set (webhostant). All 16 moved rows are now read; the full count is in the last line of the third batch.

## Third batch re-read (2026-12-21; four more moved links)

Against freshly fetched `origin/main`: overmind `42e3d96`, mlmf `c3304e2`, persistant `fe043b0`, coderipper `f6e157c7`. Existence and named facts only; nothing built or run.

| Row | Result |
|---|---|
| overmind route-models | **Corrected** (portfolio-history `36c62f5`). The row says "`ledger.py` collection-only"; `src/overmind/ledger.py` does not exist at that ref. The files are `src/overmind/results_ledger.py` and `src/overmind/harness/ledger_plugin.py`. Overmind's own `ROADMAP.md:86` (A5) still says `ledger.py`, so the name is its ROADMAP's; whether the file is still collection-only was not re-read. `providers.py` and `quota.py` exist. |
| mlmf model-files | Held. `encode_safetensors` is at `crates/mlmf-safetensors/src/encode.rs:320` (row `:272`); `encode_gguf` at `crates/mlmf-gguf/src/encode.rs:440` (held); `encode_model` and `encode_pt2` and `mlmf-core/src/write_check.rs` exist. |
| persistant durable-storage | Held. `choose()` is at `crates/persistant-core/src/choose.rs:221`; the three backend `choose.rs` files and `tests/capabilities.rs` exist. |
| coderipper static-analysis | Held in words; two drifts. `pub trait Check` is at `src/check.rs:195` and `src/checks/` exists; the CI step `coderipper fast --deny medium` is at `.github/workflows/ci.yml:74` (row `:57-63`); files under `tests/` are now 73 (row 64). |

Across the three sections (14 links re-read on 2026-12-21; the other 2 moved links, secretant `secrets` and alarmant `alert-human`, were re-read on 2026-12-20, so none is left): 1 link corrected (overmind), the rest held with drifted line numbers or counts.

## The three links with no commit named (four files), and the graph range f93483a..5c537a5 (2026-12-21)

**pm-tools (merge-gate, work-dispatch, observability).** `C:/Projects/tools` is not a git tree, but the bare repo `C:\Projects\.portfolio-history.git` snapshots it (`git ls-files tools/gm.sh` lists the file there). So each row can be dated by that file's last snapshot commit, read with `git --git-dir=C:/Projects/.portfolio-history.git log -1 -- tools/<file>`. The rows were read 2026-11-01 without a ref.

| File (row) | Snapshot commits touching it | Last one | Against the 2026-11-01 read |
|---|---|---|---|
| `tools/gm.sh` (merge-gate) | 10 | `d1aafef`, 2026-12-23 | moved after the read |
| `tools/announce-receipt.sh` (merge-gate) | 2 | `34043c5`, 2026-11-01 | at the read |
| `tools/lane-queue.py` (work-dispatch) | 5 | `640fce2`, 2026-10-31 | unchanged since before the read |
| `tools/lane-pulse.sh` (observability) | 7 | `0bcd76a`, 2026-11-12 | moved after the read |

Words re-read against the working copy today (the snapshot is a copy of the same files): `gm.sh` still takes a lock so one gate runs at a time (lines 6-10 at `d1aafef`: `mkdir /tmp/gm.lock`, stale after 15 minutes), refuses a PR whose base is not the repo's default branch, read with `gh repo view` and falling back to main if that read fails (lines 17-20 at `d1aafef`), has the version-line precheck (line 25) and the known-red advisory handling for a failing `Portfolio checks` check (lines 22-24); `lane-queue.py` header still lists GATE, LANE, RUN and IDLE; `lane-pulse.sh` header still describes silence only and a grep for cost, token and spend finds nothing. All three held; the three graph rows now cite these snapshot commits (portfolio-history `2b334b6`): merge-gate cited `gm.sh` at `d070a98` when `2b334b6` was written and was re-cited at `d1aafef` in portfolio-history `735aafa` (2026-12-26), and cites `announce-receipt.sh` at `34043c5`, work-dispatch cites `lane-queue.py` at `640fce2`, observability cites `lane-pulse.sh` at `0bcd76a`.

**Graph range `f93483a..5c537a5`.** The range holds 1 commit (5c537a5), not 5; it changed fuel sampling and run-model text only, rows read at `6eae1a397` (this repo's `ROADMAP.md` rows C53 to C56, the words check on the fuel rows). Since `5c537a5` the only graph commit is `36c62f5` (overmind, above). No other row is touched.

## What to do next

Re-run `python tools/moved_refs.py --graph C:/Projects/CAPABILITY-GRAPH.json --repos C:/Projects/tools/portfolio-repos.json --root C:/Projects` (after a `git fetch` in each repo) to regenerate the first table; words-check any row it marks MOVED whose own text has no re-read note newer than that move. A zero never clears a row.

## Fourth batch re-read (2026-12-26; the ten links `moved_refs.py` marked MOVED)

Two Sonnet agents read the rows against freshly fetched `origin/main`; existence and named facts only, nothing built or run. I spot-checked two of their findings myself (the persistant ROADMAP line 69 and sortant's `rankops = "=0.5.1"` in `Cargo.toml`); the rest are the agents' reads, not mine. No graph row is edited here: the graph is a portfolio file.

Verdict terms in this table: **wrong** the row's claim is false at the ref; **drifted** the row's words no longer match the source; **held (state; words moved)** the state the row names is still true, and the last column lists wording that moved beside it (the batch note below says which rows were then edited).

| link | origin/main read | verdict | what drifted |
|---|---|---|---|
| persistant durable-storage | 3a16876 | **wrong** | row says encrypted dump and per-table digest are not built; ROADMAP line 69 says built, PostgreSQL only (`persistant_sqlx::dump`, feature `dump`) |
| sortant rank-signals | 0ba4bd4 | **drifted** | row says `src/fuse.rs` untouched and rankops 0.3.0 pinned; `fuse.rs` changed since, and the dev-dependency is `rankops = "=0.5.1"` |
| webhostant host-serve | e61c313f | drifted (counts) | `#[test]` counts 11/7/14 are now 22/22/29 (same method reproduces the old counts at the old ref) |
| synapse tool-providers | 9432bfd6 | held (state; words moved) | the tool list has grown to 18; the row's six read as complete |
| unpopped kernels | 36c68fd9 | held (state; words moved) | `impl Backend for CpuC` now `crates/unpopped-cpu-c/src/lib.rs:100`; `#[test]` count 3280 (row 1149) |
| httpant http-stack | 25aa47a | held (state; words moved) | "one commit since, tests and docs only" is stale: three more commits, one breaking (client resolver hook, minimum Rust 1.95); adapters unchanged |
| editant tool-provider-files | 89b1121 | held (state; words moved) | version 0.4.5 (row 0.4.3) |
| secretant tool-provider-vault | 73c0f492 | held (state; words moved) | workspace 0.3.11 (row 0.3.7); still four tools |
| auditant permission-policy | 5267279f | held (state; words moved) | version 0.7.2 (row 0.6.0); `src/chain.rs` is not untouched (99 lines changed) |
| agent-loop budget-governor | 847eb5a9 | held (state; words moved) | `PooledCap` and `SpendPool` now share a spend pool across sub-agents; the row does not name them |

Not checked by the agents: the capability entries elsewhere in the graph that may repeat these counts and versions; the editant "nine write tools"; crates.io state.

**What was done with the fourth batch (2026-12-26, after pm-ants ruled these 8 rows its cluster's):** the graph rows for persistant, sortant, webhostant, httpant, editant, secretant, auditant and agent-loop were edited, words only, no state change, in portfolio-history `169dd5d` (`CAPABILITY-GRAPH.json`: 8 insertions, 8 deletions, only those 8 rows; `coverage_check.py` still flags 0 of 35 links and `partial_links_check.py` still reports 0 problems). Each row names the `origin/main` sha it was re-read at and the fetch time (2026-12-26T01:00Z). I re-read all eight from the repos myself rather than copying the agents' reports: persistant from the code (`dump`, `table_digests`, `restore` and `check` in `crates/persistant-sqlx/src/dump.rs`, with `choose()` as the control), the webhostant counts as `#[test]` attribute lines by `git grep -c` at the old and the new ref (11/7/14 at 840836e reproduce, 22/22/29 now; attribute lines, not a test run: ignored, cfg-gated and macro-generated tests would differ). The synapse and unpopped rows are not in this cluster: they went to the PM as a finding with the files, and their graph rows are unchanged.

**Synapse row and fifth batch (2026-12-26):** after pm-ants ruled it, the synapse `tool-providers` row was re-read at synapse `origin/main` 9432bfd (fetched 2026-12-26T01:06Z) and edited in portfolio-history `9bbda9d`. `crates/synapse-mcp-server/tests/adapter.rs` lines 259-285 assert exactly 18 tool names (ack, fetch, grants, join, leave, list, members, nack, revoke_share, rooms, send, set_summary, share, state_create, state_get, state_list, state_patch, whoami); a search for `vault` and `read_file` in the adapter source finds 0 files, and the control `state_patch` is in 1 file of the same directory (`88d9f29`). A fresh fetch of every checkout with a built or partial link at 01:04Z and a rerun of `moved_refs.py` leaves one MOVED link: the unpopped kernels row, which is the PM's and stays a finding. `coverage_check.py` flags 0 of 35 links. Nothing was built or run.
