# Which capability-graph rows have moved under their ref

Read 2026-12-21 from `C:\Projects\CAPABILITY-GRAPH.json` (portfolio-history `5c537a5`) and each project's fetched `origin/main`. For every built or partial link whose text names a commit, the table counts the commits since the newest such commit (`git rev-list --count <sha>..origin/main`, all paths, and again limited to the file the row cites). A zero for the cited file means that file has not changed since the read; it does NOT mean the row's sentences are true, and a non-zero count does not mean they are false. Population: 32 of the 35 links name a commit that exists in the project's checkout (the 3 pm-tools links cite absolute paths on disk and are not in git).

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
- **synapse agent-messaging, tool-providers, agent-identity-roles** (`f9e9a62d`): `Mailbox::ack` is at `src/mailbox.rs:1343` (row `:993`); `src/delivery_ack.rs`, `tests/mailbox.rs`, `tests/mailbox_crash.rs`, `crates/synapsed/tests/api.rs`, `src/roles.rs` (header still describes an increasing epoch and `Superseded`), `crates/synapsed/tests/roles_admin.rs` and `crates/synapse-mcp-server/tests/adapter.rs` all exist. Verdict: held, one line number drifted.
- **auth-framework auth** (`e1700d66`): `src/auth.rs`, `src/api/mfa.rs`, `src/protocols/paseto.rs`, `PROTOCOLS.md` and `src/server/oidc` exist. The row says 135 files under `tests/`; `git ls-tree -r` lists 171 now. Verdict: held, one count drifted.

The rest of the table is a to-do list for the next words check, not a result: those rows have not been re-read.

## Second batch re-read (2026-12-21; five more of the moved rows)

Against freshly fetched `origin/main`: lightbulb `5788491`, agentlife `2ad94aa`, webhostant `3520251`, releaseant `8960cfb`. Existence and named facts only; nothing built or run.

| Row | Result |
|---|---|
| lightbulb serve-openai-api | Held. The route `"/v1/chat/completions"` is at `src/api/openai/mod.rs:28` (row says `:21`); `chat.rs`, `completions.rs`, `models.rs` and both named test files exist; README line 12 still says "not released and the API is not stable". |
| lightbulb rank-signals | Held. `VotingAggregator` is re-exported at `src/cache/mod.rs:29` (row says `:27`); the grep for veto, tie-break and force in `eviction_policy.rs` still finds nothing. |
| agentlife agent-lifecycle | Held. All five `lane-restart` source files and `tests/cli_basics.rs` exist; `lib.rs:3` still says "Restarts a Claude Code lane session"; the README still says "Status: skeleton", so the row's "stale" remark is still accurate. |
| webhostant host-serve | Held in words (README line 4 still says the real-account tests have not run on the current code; the three source files exist). The test counts differ: the row says conformance 11, host 7, cloudflare 14; `git grep -c '#[test]'` now gives 21, 16 and 28. The row's counting method is not recorded, so only the direction (more tests) is a finding. |
| releaseant release-publish | Held. `plan.rs`, `pipeline.rs`, `ledger.rs` (header: "append-only JSON Lines ledger"), `tag.rs` ("annotated `v<version>`") and `yank.rs` exist, as do `tests/package_table.rs` and `tests/tag_cli.rs`. |

Corrected rows: none. Drifted: 3 line numbers (lightbulb two, one earlier noted in ROADMAP C53) and one count set (webhostant). Rows not yet re-read from the moved list: secretant secrets, alarmant alert-human (re-read 2026-12-20 for its text), coderipper static-analysis, overmind route-models, mlmf model-files, persistant durable-storage.
