# Partial links in the capability graph: what is missing, per row

## How to read the graph (for a cold reader)

`C:\Projects\CAPABILITY-GRAPH.json` is one JSON file kept in the bare repo `C:\Projects\.portfolio-history.git` (read it with `git --git-dir=C:/Projects/.portfolio-history.git show HEAD:CAPABILITY-GRAPH.json` or open the file in the work tree, which is the copy to read; the bare repo keeps its history). It says which project provides which capability. Its top keys, read 2026-12-28:

- `capabilities`: 41 entries, each `{id, name, needs}`. `needs` names other capability ids.
- `projects`: 44 entries, each with `id`, `name`, `kind` and `provides`. A `provides` link is a list: `[capability id, state, path, text]`. `path` is a file or folder the row cites; `text` is the reader's note, with the commit it was read at and what was and was not checked. The `claude-code` entry also has `presents`.
- `status_values`: the five states `claimed`, `built`, `partial`, `planned`, `none`. `claimed` is a PM claim with no evidence; `partial` means a cited file exists and the row's text names what is still missing (that missing part is this page's table); `built` and `partial` need a path on that project's `origin/main` (the three pm-tools rows are the exception: `C:/Projects/tools` is not a git tree, so they cite an absolute path on disk and have no ref); `planned` means a design only; `none` means a placeholder. A row's text says whether anything was built or run: for most rows it says "not built or run by CapAnt", so `built` means "a file exists and the project says so", not "CapAnt ran it".
- `unplaced` and `gaps_noted_by_pm`: items with no project yet, and the PM's list of gaps.

Three checks, all read-only. `capability_graph.py` is in `C:\Projects\tools`; `coverage_check.py` is in this repo's `tools/` (run it from the repo root):

- `python C:/Projects/tools/capability_graph.py` checks the file's shape; `--gaps` lists capabilities with no confirmed provider, meaning no project holds a built or partial link for it (7 on 2026-12-28: context-window, session-store, token-tools, tool-host, harness-adapter, eval-harness, wait-supervision; the output adds "claimed by claude-code" where only Claude Code claims it, and "nobody claims it" otherwise); `--evidence` reads each cited path.
- `python tools/coverage_check.py --graph C:/Projects/CAPABILITY-GRAPH.json --repos C:/Projects/tools/portfolio-repos.json --root C:/Projects` (this repo's `tools/`) tests that each built or partial row's path exists at every commit its text names and at `origin/main`. It tests existence only, not that the row's words are true.
- The words check is by hand: open the cited ref and read whether the row's sentences hold (this repo's `ROADMAP.md` rows C51 to C56: of 24 rows checked by hand, 5 needed correction).

To read a row: find the project, find the link, then read `text` for its ref and its limit before trusting the state. A row is only as current as the ref it names: its sentences were true of the files at that commit, and later commits can make them false (a "no HTTP server" sentence was true only of the old ref, ROADMAP C51 to C56), so open that ref, or `origin/main`, and read whether each sentence still holds.


Read 2026-12-28 from `C:\Projects\CAPABILITY-GRAPH.json` (portfolio-history `dba329b`, 41 capabilities, 38 built or partial links), then split by state. Each row below is one `partial` link; the "missing" column is the graph row's own text, shortened, and the ref is the one the row names. Nothing here was built or run by CapAnt, and no project's tree was read again for this page; it is a view of the graph, so it is only as current as each row's ref. Re-run the words check (ROADMAP C51 to C56) before relying on a row.

Population: 23 partial links over 19 projects (38 built or partial links in all; the other 15 are `built`; the graph holds 55 links in all, the rest being 15 claimed and 2 planned, which this page leaves out).

| Project | Capability | File named | What is missing, by the row's own text |
|---|---|---|---|
| fuel | run-model | `fuel-inference/src/scheduler.rs` | scheduler observability and priority admission for a serving host (Fuel ROADMAP row 33, none started); prefix-cache counters are done (row 32, 0.20.64) |
| fuel | kv-cache | `fuel-kv-pool/src/lib.rs` | export and restore of a session's KV state (row 132, lightbulb#275), not started |
| lightbulb | rank-signals | `src/cache/eviction_policy.rs` | veto, force, tie-break and a decision record; the weighted voter is for KV eviction only |
| sortant | rank-signals | `src/fuse.rs` | no separate decision-record type seen in the README (src not searched) |
| sageant | knowledge-store | `src/store.rs` | read from file names and README only (pm-ants ruling: partial, not built) |
| overmind | route-models | `src/overmind/providers.py` | a gateway service (it is a Python client); Overmind ROADMAP A5: model cards, a ledger the router reads, a spend book |
| mlmf | model-files | `crates/mlmf-safetensors/src/encode.rs` | conversion between formats (an ml-convertant row, not read) |
| synapse | tool-providers | `crates/synapse-mcp-server/src/lib.rs` | messaging only: no vault or files tool provider |
| agentlife | agent-lifecycle | `crates/lane-restart/src/launch.rs` | Claude Code only, not any agent |
| secretant | tool-provider-vault | `crates/secretant-mcp` | unpublished; four value-free tools; no `run_with_secret` (held on a `SecretRun` consent kind) |
| webhostant | host-serve | `src/host.rs` | the Cloudflare adapter is unverified against a real account |
| webservant | host-serve | `src/lib.rs` | local serving only: no deploy to a remote host (that is webhostant) |
| auditant | permission-policy | `src/chain.rs` | the audit half only, not allow or deny |
| alarmant | alert-human | `src/raise.rs` | `README` says "pre-release, not yet run live end to end" (e6bb106) |
| pm-tools | merge-gate | `C:/Projects/tools/gm.sh` | no tests for gm.sh or announce-receipt.sh in tools/tests; tools is not a git tree, so no ref |
| pm-tools | work-dispatch | `C:/Projects/tools/lane-queue.py` | it reports; assigning work is the PM by hand; no test |
| pm-tools | observability | `C:/Projects/tools/lane-pulse.sh` | liveness and silence only: no cost view; no test |
| editant | tool-provider-files | `crates/editant-server` | Markdown notes only; unpublished |
| agent-loop | budget-governor | `src/budget.rs` | the fleet cap, blocked on the Claude Code cost source (AgentLife lane) |
| agent-loop | agent-loop | `src/driver.rs` | sub-agent code exists (`src/subagent.rs`, `SubAgentTool`, read at `b4379bb`); whether it is complete was not read (the project's ROADMAP S2 still says in progress) |
| role-system | agent-identity-roles | `src/role.rs` | the identity half: roles and permissions for users, groups, services and devices, no agent subject or agent identity seen (read at `a5afc10`) |
| surfaceant | expose-program | `src/lib.rs` | no public relay (you run your own); edge, Worker and root crate unpublished; CPU time and cold start not measured (read at `b361377`) |
| wasm-sandbox | sandbox | `src/security/capabilities.rs` | the README says to consider additional security measures for production use; nothing run, no search for escapes or limits (read at `c2cbdeb`) |

## Who holds each missing piece

Grouping the rows above by the owner named in the row. A piece with no named owner stays under "none named".

- **The project's own roadmap names it:** fuel run-model (row 33), fuel kv-cache (row 132), overmind route-models (A5).
- **Another lane or project holds it:** mlmf model-files (ml-convertant), agent-loop budget-governor (AgentLife, the Claude Code cost source), webservant host-serve (webhostant).
- **Blocked on a decision or consent kind:** secretant tool-provider-vault (`SecretRun`).
- **Unverified or unrun, not a missing feature:** webhostant, alarmant, sageant (read from file names and README only), wasm-sandbox.
- **Narrower by design:** auditant (the audit half, not allow or deny), editant (Markdown notes only), role-system (roles, not agent identity).
- **Narrower than the capability's name:** synapse tool-providers (messaging), agentlife agent-lifecycle (Claude only), lightbulb rank-signals (eviction only), pm-tools observability (no cost view), surfaceant expose-program (you run your own relay).
- **A roadmap row exists:** agent-loop sub-agents (S2 in progress, S4 open, at `90c6b12`).
- **No roadmap row anywhere:** agentlife any-agent (owner: none while the lane is not running).
- **None named, tests absent:** the three pm-tools rows (no tests in tools/tests for any of them).

The counts above are of rows read from the graph at the time, by hand; they are a grouping, not a measurement of the projects.

## Where a lane can take it (file and line, read 2026-12-20)

Read with `git grep` at each project's fetched `origin/main`, ROADMAP or README text only; nothing built or run.

| Project | Piece | Where | Ref |
|---|---|---|---|
| fuel | scheduler observability and priority admission | `ROADMAP.md:323` (row 33, "NONE STARTED") | `6eae1a397` |
| fuel | KV export and restore for lightbulb's checkpoints | `ROADMAP.md:449` (row 132, "NOT STARTED", asked by lightbulb#275) | `6eae1a397` |
| overmind | routing: model cards, results ledger, quota view, spend book | `ROADMAP.md:86` (A5; paid providers need CireSnave's explicit approval, `ROADMAP.md:128` D5) | `42e3d96` |
| webhostant | real-account run of the Cloudflare adapter | `README.md:4` ("tests against a real account have not run on the current code"), `README.md:63` | `3520251` |

Placed after a second read (2026-12-20 19:56Z):

| Project | Piece | Result | Ref |
|---|---|---|---|
| agent-loop | sub-agents | `src/subagent.rs` defines `SubAgentTool` (`ROADMAP.md:49`, S2, in progress; S4, concurrent tool calls, `ROADMAP.md:51`, open) (re-read 2026-12-28) | `90c6b12` |
| agentlife | any agent, not Claude Code only | no row, lane not running (PM ruled no wakes, relayed by pm-ants 2026-12-20); graph row `agentlife` `agent-lifecycle` at `crates/lane-restart/src/launch.rs` says "Claude-only, not any agent": the same grep over `ROADMAP.md` and `README.md` finds O-rows for lane-restart upkeep (`ROADMAP.md:28`, `:41`, `:46`, `:47`) and a retired claude-peers note (`README.md:3`), none about other agents | `2ad94aa` |
| pm-tools | merge-gate, work-dispatch, observability | tests: `tools/tests` holds only `test_capability_graph.py` and `test_gh_webhook_receiver.py` (the control: `ls` lists both); none for `gm.sh`, `announce-receipt.sh`, `lane-queue.py` or `lane-pulse.sh`, which all exist in `tools/` | not git |

Still not placed: the rest of the table, whose rows name no roadmap line; a lane takes them from the graph row.
