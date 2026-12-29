# Agent-stack gap list

Docs-only note for pm-ants' [TASK] (2026-11-21). Compares `C:\Projects\AGENT-STACK.md` (DRAFT, PM, 2026-10-31) with `C:\Projects\CAPABILITY-GRAPH.json` as read on 2026-11-21. Not checked against any project's code; a row is a reading of the graph, not a probe. Nothing here is decided.

Method: every capability id in the graph, listed with its providers and states (`provides` entries per project). "No provider" = zero `provides` rows. "Claude-only" = the only providers are Claude Code rows, which are `claimed` and not ours.

## Refresh, 2026-12-15

Re-read `C:\Projects\CAPABILITY-GRAPH.json` as it stood on disk on 2026-12-15 (41 capability ids; last tracked commit `b413bc7`, 2026-12-04, in `.portfolio-history.git`, and lanes edit the file, so the disk copy may be newer than that). `AGENT-STACK.md` was not re-read. A row is a reading of the graph, not a probe of any code. Where the sections below differ from this one, this one wins for graph state; their owner notes still stand.

**Re-checked 2026-12-16 (unchanged):** the graph on disk (41 capability ids, last tracked commit still `b413bc7`) gives the same four no-provider ids, the same six `claimed`/`none`-only ids, the same sixteen `partial`/`planned` ids with no `built` provider, and the same eleven unplaced entries as listed here (computed from the file, not read by eye); 15 ids have a `built` provider. A reading of the graph, not a probe; `AGENT-STACK.md` and owner statements were not re-read.

**Not-re-checked items, re-read 2026-12-16** (crates.io API and `git show` at each repo's `origin/main`; reads, nothing built or run):
- `rig` (agent-loop's engine; re-read 2026-12-19 at agent-loop `b63b15b`, 0.10.1, and 2026-12-18 at `2ee48d7`, `publish = false`: still `rig-agent` and `rig-core` `0.47.2`, newest stable 0.47.2, pre-release `0.48.0-rc.2` still newest overall): earlier read, agent-loop `8a26851` depends on `rig-agent` and `rig-core` `0.47.2` (this list said 0.46.0 on 2026-11-21). crates.io: newest stable 0.47.2; a pre-release `0.48.0-rc.2` (2026-12-13) is newest.
- `goose-agent`: crates.io newest `0.1.0-alpha.15` (2026-11-30, unchanged at the 2026-12-18 read; this list said alpha.13). Still not an agent-loop dependency (its `Cargo.toml` names no goose crate); `docs/GOOSE-ASSESSMENT.md` is still on main.
- `rmcp`: crates.io newest `3.16.0` (read 2026-12-18; `3.15.0` on 2026-12-15; this list said 3.8.0). Still not an agent-loop dependency (no `rmcp` in its `Cargo.toml`).
- budget-governor: `docs/BUDGET-GOVERNOR.md` landed in agent-loop (#51, `9b82f7a`, 2026-11-22), unchanged at last read; its status line then read "DRAFT for the PM gate. Note only, no code, nothing built". **Status now (re-read 2026-12-19 at agent-loop `b63b15b`, 0.10.1: `Driver::set_budget`, `Driver::allow_unreported_usage`, `StopReason::UsageUnreported` still present, `tests/budget.rs` still 15 test attributes; `RunConfig::max_turns` was removed in #68, not part of the cap; fleet cap and harness-adapter unchanged, `docs/BUDGET-GOVERNOR.md` status table unchanged since 2ee48d7; not run): in-run cap built (agent-loop #64, `f7212c3`, 2026-12-18, first read at that commit: `src/budget.rs`, `Driver::set_budget` with a `TokenCap`, `tests/budget.rs` with 15 test attributes, not run by capant; the cap needs the provider to report usage, because a capped run stops on a response with none unless `Driver::allow_unreported_usage` is set; the PM's relayed 12-17 approval is its basis); fleet cap blocked on the Claude Code cost source (AgentLife lane, read-only measurement). The graph row is `partial` (CAPABILITY-GRAPH.json, evidence `src/budget.rs`).** See agent-loop `docs/BUDGET-GOVERNOR.md`.
- EditAnt: `editant` `origin/main` `f201c0e`, `Cargo.toml` version 0.2.2; crates.io has only `0.0.0` (2026-11-19). Its README still describes Markdown only; no other format is mentioned.
- `fuel-kv-pool`: crates.io newest `0.97.1` (2026-12-16). The Fuel rows are re-read in point 4 below (2026-12-16); the test count quoted there was not re-run.
- Not re-read: the PM rulings (relayed, never re-read from the PM) and any project's code beyond the files named above.

**Changed since 2026-11-21:**
- `secretant` is now `built` for `secrets` (it was `none`). Row B `secrets` is closed.
- `kv-cache` is a graph id (fuel `partial`), so row D "model-side cache" has its id; the policy half (Lightbulb) is still not a provider.
- `tool-provider-vault` and `tool-provider-files` exist as ids. `tool-provider-vault` had no provider in the graph until 2026-12-19; secretant's own `origin/main` (`3c776eb`, 0.3.4) now has the face: workspace member `crates/secretant-mcp` (README: "not published"), four tools `list_names`, `ledger_read`, `verify_placement`, `deliver`, none returns a value, with tests `tests/no_value.rs`, `gate_and_perms.rs` and `status_words.rs`. capant read file names and the README only; it did not build or run it. The graph now has secretant `partial` for it (evidence `crates/secretant-mcp`; pm-ants ruled partial, not built, 2026-12-19; `run_with_secret` is held on a `SecretRun` consent kind), added by capant in portfolio-history `b17a63d`. `tool-provider-files` is editant `planned` in the graph. Re-read 2026-12-19 at editant `origin/main` `9c84cf4` (0.4.1, README: "unreleased, pre-1.0", nothing published): `crates/editant-server` serves MCP over stdio and HTTP with ten-plus tools (read: `read_notes`, `read_outlines`, `read_sections`, `list_notes`, `search_notes`; write: `create_notes`, `append_notes`, `edit_sections`, `replace_text`, `preview_sections`, `apply_sections`, `edit_properties`, `move_notes`, `delete_notes`), with tests under `crates/editant-server/tests/` (`api.rs`, `e2e.rs`, `http.rs`, `oauth.rs`, `readme.rs`). Markdown notes only, not arbitrary files. capant read the README and file names; it did not build or run it. The graph row is now `partial` (pm-ants ruling 2026-12-19; portfolio-history `1d7f0a1`), not built: nothing run, `editant` 0.0.0 is a placeholder on crates.io and `editant-server` is 404 there. `capability_graph.py --evidence` prints UNMAPPED for it because `portfolio-repos.json` has no repo for `editant` (not edited by capant).
- `presents` now has a second use: lightbulb presents `run-model` from fuel. The open question in `SCOPING-PRESENTS-FIELD.md` (data and a definition missing) is narrower, not closed.

**Still with no provider (3 of 41, plus the vault id):** `harness-adapter`, `eval-harness`; and the vault id (now `partial`, see below; `budget-governor` is `partial` since 2026-12-18: in-run cap only). The PM's `gaps_noted_by_pm` also lists `observability` and `permission-policy`/`tool-host` outside Claude Code; `observability` has pm-tools `partial`, the other two are `claimed` by claude-code only.

**Still only `claimed` or `none`:** `agent-loop` (claude-code, overmind), `context-window`, `session-store`, `tool-host`, `permission-policy` (claude-code only), `expose-program` (surfaceant `partial` since 2026-12-26).

**Still `partial` or `planned`:** `model-files`, `run-model`, `kv-cache`, `route-models`, `rank-signals`, `token-tools`, `knowledge-store`, `tool-providers`, `tool-provider-files`, `agent-lifecycle`, `wait-supervision`, `work-dispatch`, `merge-gate`, `observability`, `host-serve`, `alert-human`.

**Unplaced** (the graph's `unplaced` list, unchanged): cpufish, capant, bonefish, rockfish, openclownfish, easyants, licence-tools, community, ThinkersFoundation, Humboldt, Thinker's Journal.

**Not re-checked:** the owner statements in the Open and Owner-check sections below (agent-loop, editant, the PM rulings), whether the `budget-governor` note has since landed, and any project's code.

## A. No provider in the graph
| Capability | Stack layer | Note |
|---|---|---|
| harness-adapter | G | AGENT-STACK: "does not exist". Graph `gaps_noted_by_pm` agrees. Belongs to the agent-loop lane (designed with C). |
| budget-governor | H | Only `tools/lane_models.py` exists (outside the graph's providers). In-run cap built in agent-loop (#64, `f7212c3`; graph `partial`); fleet cap blocked on the Claude Code cost source (AgentLife lane). |
| eval-harness | candidate | Source CireSnave 2026-11-01: "we're not ready to even start that yet". What Verify scores is undefined. |

## B. Provider exists but is Claude Code only, or only `claimed`/`none`
| Capability | Layer | Providers |
|---|---|---|
| agent-loop | C | claude-code `claimed`, overmind `claimed` |
| context-window, session-store | C/F | claude-code `claimed` only (durable-storage is covered by persistant `built`) |
| tool-host | D | claude-code `claimed` only; "none of ours" |
| permission-policy | E | claude-code `claimed` only (sandbox has antspawn `built`; human-approval has consent `built`) |
| secrets | cross-cutting | secretant `none` |
| expose-program | not in stack | surfaceant `partial` (since 2026-12-26; no public relay) |
| model-files, run-model | A | mlmf `partial`; run-model fuel `partial`, lightbulb/ollama `claimed` |

## C. Covered but only `partial` / `planned`
route-models (overmind partial), tool-providers (synapse partial), agent-lifecycle (agentlife partial), work-dispatch, merge-gate, observability (pm-tools partial), host-serve (webhostant partial), alert-human (alarmant partial), rank-signals (lightbulb partial, sortant planned), token-tools (tokenant planned), knowledge-store (sageant planned), wait-supervision (agentlife planned).

## D. Named in AGENT-STACK.md but absent from the graph as a capability id
| AGENT-STACK item | Why it is a gap |
|---|---|
| Events in Synapse (non-lane publishers, topic subscriptions) | Candidate with a CireSnave 2026-11-01 source; no capability id. Rooms (built, fan-out to joined members) are not events: no non-lane publisher, no typed events, no delivery to an offline subscriber. Scoped in `SCOPING-SYNAPSE-EVENTS.md`. Board 359 design call. |
| Hierarchical-file edit tool (MCP) | Owner: EditAnt (editant confirmed 2026-11-22, relayed by pm-ants). Its MVP is Markdown heading-sections only (editant SPEC 2); JSON/TOML/code are a non-goal for now. So the gap is "other formats", not "the tool". No capability id yet. |
| Model-side cache (KV, prefix) as its own layer | Folded into `run-model`; AGENT-STACK says the boundary with Fuel's scheduler is blurry. |
| Split of A (model files / library / runner / server) | Graph already splits kernels, ml-library, model-files, run-model, serve-openai-api; matches the "A is at least three layers" revision. |
| Split of H (lifecycle, messaging/identity, dispatch, governor, gates, observability) | Graph has these as separate ids; only `budget-governor` and `observability` lack a real provider. |
| Presents vs implements | Graph has a `presents` field on claude-code only; no other project records it. |
| D2 tool providers for vault and file tools | Linked 2026-11-24 (PM edit): `tool-provider-vault` and `tool-provider-files` split from `tool-providers`, each needs `permission-policy`; `tool-provider-files` is `planned` under editant (Markdown only); `tool-provider-vault` has no provider and needs the threat note `THREAT-NOTE-VAULT-TOOL.md` decided first. |

## E. Graph-side notes
- Unplaced projects (no capability row): cpufish, capant, bonefish, rockfish, openclownfish, easyants, licence-tools, community, ThinkersFoundation, Humboldt, Thinker's Journal.
- Claude Code rows are all `claimed` (PM claims); no lane can confirm them, so C-F cannot reach `built` for a project of ours until a replacement exists.

## F. What the agent-loop notes add (read 2026-11-21, first 4000 bytes of each of docs/LOOP-CORE, HARNESS-ADAPTER, TOOLS, SANDBOX, SESSION; ARCHITECTURE seen but not relevant here)
Source: `ThinkersJournal/agent-loop` main via `gh api`; notes are DRAFT, nothing built there. Only the opening of each was read; sections past that are not covered here.
- C, D, E, F, G now have design notes, so those layers are no longer undesigned; they remain unbuilt, so B-section rows stay unprovided by anything of ours.
- The notes name adoption candidates that the graph has no project for: goose-agent (C), codex-rs (C, E), rmcp (D, MIT/Apache-2.0 MSRV 1.88), rig (F, read at `4908f428`). A capability graph row needs a `provides` project for them, or a rule that outside crates are not graph entries. Question for agent-loop.
- G (harness-adapter) is designed in `HARNESS-ADAPTER.md` as a Synapse-carried face; the notes mark Claude Code's `cost` as UNVERIFIED, so `budget-governor` and `observability` have no cost source today.
- E1/E2 split: AntSpawn (`sandbox`, built) covers only E2 for one job; no E1 policy provider of ours exists. Consent (`human-approval`, built) is the asker.
- `agent-lifecycle` needs `harness-adapter` in the graph (`needs`), so it cannot be fully `built` until G exists.

## Open
- agent-loop design-round date: pm-ants 2026-11-21 says no round is scheduled.
- Answered by agent-loop 2026-11-21 (its message, read from its own docs on main): rig (rig-agent/rig-core 0.46.0) is its adopted engine and a Cargo.toml dependency; goose-agent alpha.13 and rmcp 3.8.0 are assessed only (docs/GOOSE-ASSESSMENT.md, docs/LOOP-CORE.md), neither a direct dependency; codex-rs is read only for E and G, not a dependency. So only rig is a candidate graph entry (provider for agent-loop, C); the others are not providers. Not re-verified here.
- budget-governor: nothing of ours enforces one. rig-agent has max_turns and cumulative usage(); no spend cap or policy. agent-loop's view: the cap belongs at the Driver layer as a policy over that usage; the owner was a PM ruling.
- PM ruling (relayed by pm-ants 2026-11-21, not re-read from the PM): budget-governor goes to agent-loop as a design note, no code yet. capant keeps this list current and reviews that note when it lands. Row A (budget-governor) owner: agent-loop (design note pending).

## Owner check (2026-11-22)
Each row above against agent-loop's answers (F and Open). Not checked against code.
- Owner now known: budget-governor (agent-loop, per the ruling); harness-adapter (agent-loop, row A); rig as agent-loop's engine (agent-loop, C); eval-harness (agent-loop, named with the harness adapter in the PM ruling, relayed by pm-ants 2026-11-22; CireSnave's 2026-11-01 "not ready to start" still stands, so owner is not a start date).
- Hierarchical-file edit tool now has an owner: EditAnt (confirmed by editant 2026-11-22 via pm-ants; MVP Markdown heading-sections only, other formats a non-goal for now; SPEC 2 not read by capant). Four rows are unowned, ranked below owned rows (PM ruling 2026-11-21, relayed by pm-ants; demand orders work, never whether). When a lane has free capacity the highest is picked first. pm-ants has put them to the PM. Ranking below is capant's proposal, not a ruling:
  1. D2 links for vault and file tools: smallest and concrete (`tool-providers` lists synapse only; add secretant and file-tool links as providers). Scoped in `SCOPING-D2-VAULT-FILE-TOOLS.md` (capant took it 2026-11-22, pm-ants [TASK]). Graph links done by the PM 2026-11-24; what remains is owners (see that note and `THREAT-NOTE-VAULT-TOOL.md`).
  2. Events in Synapse: board 359 design round; rooms give fan-out, the gap is non-lane publishers, typed events and offline delivery. Scoped in `SCOPING-SYNAPSE-EVENTS.md` (capant took it 2026-11-22, pm-ants [TASK]).
  3. `presents` field beyond claude-code: graph schema question, cheap but touches PM-owned graph. Scoped in `SCOPING-PRESENTS-FIELD.md` (no schema change needed: the tool already validates and draws it; data and a definition are missing).
  4. Named kv-cache, Fuel partial (pm-ants 2026-11-23). Scoped in `SCOPING-MODEL-SIDE-CACHE.md` (2026-11-22): Fuel's rows already split mechanism (Fuel) from policy (Lightbulb); what is missing is only a graph id. Blocked on the PM for the id only. Fuel lane confirmed `partial` 2026-11-23 (fuel origin/main f747717f4; `cargo test -p fuel-kv-pool`: 42 passed): block pool with prefix sharing and `CacheStats` counters built (tests `stats_count_hits_misses_commits_and_evictions`, `a_broken_chain_stops_at_the_first_miss`); session KV export/restore not started (Fuel ROADMAP row 132, lightbulb#275); the pool is not wired to a consumer inside Fuel. Re-read 2026-12-16 at fuel origin/main fa883ac3f (Fuel ROADMAP read, not run): `partial` still holds. Row 132 (KV export/restore) is still NOT STARTED. Row 150 (prefix reuse at admit) is headed "FUEL HALF BUILT 2026-12-08, no consumer wired". Row 151 (session fork) is headed "BUILT 2026-12-08, CPU only", but its own body says it has no fork call (0 hits for `fork` in `fuel-kv-pool/src/lib.rs`): Fuel's two statements disagree, quoted as Fuel's. The graph entry (`kv-cache`, needs `run-model`) is unchanged on disk.

## Review of agent-loop's budget-governor note (2026-11-22)
Reviewed `docs/BUDGET-GOVERNOR.md` at agent-loop branch `budget-governor`, commit 4946e7f (note only, no PR yet). Its source citations were spot-checked at agent-loop `1a8c892`: `max_turns` (`src/run.rs:35`), `Event::Usage` (`src/events.rs:24`), and the two `Usage` emits in `src/driver.rs` (compaction and the main call) all say what the note says. Not run; nothing in it is built.

What it enforces, and where: an in-run cap (layer C) as a `BudgetPolicy` evaluated at turn boundaries, stopping through the existing soft stop; the fleet cap (layer H) is left to AgentLife, fed by the G `cost` report. That split is sound and creates no standing work.

Points for agent-loop and the PM:
1. **Fleet policy input is THROTTLE.md, not a limit the governor invents.** Portfolio CLAUDE.md says cost is "a routing constraint, not a stop-work order" and that throttling is read only from `THROTTLE.md`. A governor that stops runs on its own number would act as a stop-work order. The note cites the cost rule as the reason a fleet cap is wanted; it should say the cap is opt-in and its source is the PM-set status, with the in-run cap a per-run safety, not a fleet policy.
2. **Token fields are `Option<u64>`** (`src/events.rs`), so an unreported counter is `None`. The note's "unknown is not zero" rule for cost should say the same for tokens: a `None` must not add 0 to the total. A cache-read or cache-write count is not in `Usage` (grep of `src/events.rs` for "cache": no hit), so a token cap over-counts cached input; say whether that is accepted.
3. **Overshoot is bounded only by a turn plus a batch.** The policy runs after each response and a soft stop finishes the batch, so one parallel tool batch can run past the cap. State the bound, or note that it is accepted.
4. **Budget scope across a resume.** The note makes stop-save-resume the path, but does not say whether cumulative usage carries over a resume. If it does, a resumed run stops again at once; if it does not, the cap is per-segment. Pick one (run, session or day) before decision 1.
5. **Synapse "has no subscribe or topic" is stale.** Rooms are built at synapse 3f5726e (see `SCOPING-SYNAPSE-EVENTS.md`). The fleet-cap blocker is narrower: no non-lane publisher and no typed event, so a G `cost` report has no tool identity to post as. Decision 3 (Claude Code cost source, unowned) is untouched by this.
6. **Eval-harness row:** consistent with this list: not started, CireSnave 2026-11-01 "not ready", owner agent-loop is not a start date.
7. **Harness-adapter row:** consistent; its Synapse-transport blocker should cite point 5.

Verdict: the note can go to the PM gate as a draft after points 1 and 4 are answered; 2, 3 and 5 are edits, not blockers. This is a review, not a ruling.

### Closure of points 1 and 4 (2026-11-22)
Read at agent-loop `origin/main` 9b82f7a (#51 merged), `docs/BUDGET-GOVERNOR.md`: point 1 is answered (lines 52-54: the fleet cap is opt-in and reads `THROTTLE.md`, "nothing here defaults to stopping a lane") and point 4 is answered (line 45: usage is not carried across a resume today; the host keeps the running total or saved state gains it, left as a decision). Both blockers in the verdict are cleared. Points 2, 3 and 5 were not re-read, so they stay open as edits. The note's status table still marks the in-run cap "designed, not built" and the fleet cap "not designed past section 3"; this list keeps `budget-governor` as owned by agent-loop, no provider.

### Closure of points 2, 3 and 5 (2026-11-24)
Re-read `docs/BUDGET-GOVERNOR.md` at agent-loop `origin/main` 9b82f7a (`git show`, not a working tree). Point 2 is answered (lines 40-42: token fields are `Option`, `None` is unknown not 0; cache read/write counts are not modelled and a cache-aware cap is deferred, which accepts the over-count). Point 3 is answered (lines 43-44: overshoot is one turn plus that turn's tool batch, "a ceiling with that slack, not a hard limit"). Point 5 is only half answered: line 73 concedes the "no subscribe/topic" blocker is stale but says "not re-read here" and does not name the narrower one, so it stays open as an edit: the fleet-cap blocker is no non-lane publisher and no typed event for a G `cost` report (see `SCOPING-SYNAPSE-EVENTS.md`). Not run; nothing in the note is built. Net: points 1-4 closed, point 5 open as one edit to agent-loop's section 5.

## Capabilities with no built or partial link (read 2026-12-20, graph at portfolio-history `0cd8f0b`)

From `tools/coverage_check.py` (35 links; 33 of the 41 capability ids have one; all cited paths exist). The turn loop (`agent-loop`) left this list the same day: agent-loop is a project with a `Driver`, and its row is `partial` at `bbd369a` (`src/driver.rs`; the turn loop and tool dispatch exist, no sub-agent code in `src`; PM ruling relayed by pm-ants). "Plausible provider" is only what the graph's own text says; nothing here was read in the provider's repo.

| id | name | state and who | ruling (PM, relayed 2026-12-20) |
|---|---|---|---|
| eval-harness | Eval harness with published, Verify-scored evaluations | no row | stays unrowed: CireSnave 2026-11-01 "not ready" |
| token-tools | Token counting, budgeting, streaming detokenizing, special-token guarding, tokenizer fingerprints | tokenant, `planned` | planned is the honest state; no lane woken |
| wait-supervision | Waits that cannot be forgotten: lane wake-ups and supervisor callbacks | agentlife, `planned`; needs `agent-lifecycle` | planned is the honest state; no lane woken |
| expose-program | Expose any program on the Internet | surfaceant, `partial` since 2026-12-26 (relay, client crate and wire protocol; no public relay); needs `host-serve` (webhostant and webservant, partial) | no longer without a link (2026-12-28) |
| harness-adapter | One outward face any harness shows: identity, inbox, activity, soft-stop, cost | no project in the graph | outside |
| context-window | Fill and compact the context window | claimed by claude-code only | outside |
| tool-host | Tool host inside a harness (MCP client, native tools) | claimed by claude-code only; the PM's gap note says outside Claude Code there is none | outside |
| session-store | Durable transcript, resume, memory | claimed by claude-code only | outside |
