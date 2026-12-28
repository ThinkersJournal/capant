# Scoping note: what CapAnt would record for `token-tools`

Docs only; no code (ROADMAP C60, pm-ants [TASK] capant-order-and-next-rows). A sketch of how the capability could be probed, not a decision: the capability id, its granularity and any build belong to the PM and CireSnave.

## What is true today
- `token-tools` is `planned` in the capability graph, with one project, `tokenant`. crates.io `tokenant` is 0.0.0, description "Reserved name for TokenAnt: token counting, budgeting and tokenizer tools for LLM programs. No code yet." (read 2026-12-26).
- The scope below comes from `C:/Projects/TOKENANT-CONCEPT.md`, the PM's draft of 2026-11-01. I did not verify its claims about where token code lives today; they are the PM's reading, not mine.

## The pieces, and what a probe could show
CapAnt stores a yes only with a probe that ran and a positive control. For each piece in the concept draft (section 3), the probe I would propose, and its control:

| Piece (concept section 3) | Probe | Control that the probe can say no |
|---|---|---|
| 1 One `Tokenizer` interface | encode then decode a fixed ASCII string and get it back | a string with a byte the vocabulary lacks must not round-trip silently |
| 2 Counting, exact and estimate | exact count of a fixed string equals a number written down from the backend's own count; the estimate stays within its stated bound | a longer string must give a larger count |
| 3 Budgeting | pack chunks into a budget of N tokens and check the packed text counts at most N | a budget of 0 must give an empty pack |
| 4 Streaming detokenizer | feed a multi-byte character split across two chunks; the joined output equals the whole decode | cutting at a byte boundary of a one-byte character must not change the output |
| 5 Special-token guard | text containing a special token's literal is encoded; the special token id must not appear | the same text with the guard off must contain the id |
| 6 Tokenizer fingerprint | the same tokenizer files give the same fingerprint twice | two different tokenizers give different fingerprints |
| 7 Vocabulary tools | diff of a vocabulary with itself is empty | diff against a different vocabulary is not |
| 8 Usage record | a record round-trips through its text form | a record with a changed count differs |

Pieces 1 to 6 and 8 have a small pure-function probe; piece 7 depends on what the tool returns. None needs a network or a model.

## What CapAnt cannot decide
- Whether `token-tools` stays one capability or becomes eight (graph rows are portfolio-wide; the PM decides ids).
- Which backends count: the concept draft names the Hugging Face `tokenizers`, `tiktoken-rs`, GGUF-embedded and RWKV tokenizers. A probe per backend means one row per backend, as for any provider.
- Budget and cost policy, sampling and chat templates: the concept draft puts them outside the library, so no probe is proposed.

## Next step if the PM wants it
A prober for the pieces above could be written once `tokenant` has code; until then the only honest row is `planned`.
