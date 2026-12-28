# CapAnt

Pick the backend that can really do the job, and know why. You list what you NEED; providers record what they can do, with evidence; CapAnt returns the providers that qualify, ranked, and says why each other one did not. No evidence means `unverified`, never "probably yes".

```rust
use capant::*;

let id = |s: &str| CapabilityId::new(s).unwrap();
// A provider is a named backend; its surface says which version of it the matrix rows are about.
let provider = |name: &str| Provider::new(name, vec![Surface::new(name, "1", Config::new())]).unwrap();

// What each backend can do. A `Yes` only counts with the probe that showed it.
let mut matrix = Matrix::new();
matrix.push(Row::capability(id("kv.get"), "mem", "1", State::Yes).evidence(Evidence::probe("kv::get")));

// What I need, then ask. `Context::new(now, environment)`: `now` is seconds since the epoch (rows never age unless you set `policy.max_age_secs`).
let need = Need::new(vec![id("kv.get")]);
let eval = evaluate(&[provider("mem"), provider("fs")], &need, &matrix, &Context::new(0, Config::new())).unwrap();

assert_eq!(eval.satisfying().map(|e| e.provider.as_str()).collect::<Vec<_>>(), ["mem"]);
// `fs` has no row, so it is rejected, and the error says why (`provider `fs` is not certified for: kv.get [unverified (no row)]`):
let why = eval.check("fs").unwrap_err().to_string();
assert!(why.contains("kv.get [unverified (no row)]"), "{why}");
```

Paste it inside a `fn main()` or a `#[test]`; a `struct` or `impl` (such as the `Prober` below) goes outside it. Add the crate with `cargo add capant` (or pin an exact version with `capant = "=x.y.z"`). This block is compiled and run by `cargo test`.

A row only counts when it can prove itself. A `Yes` with no probe, or older than your window, is `unverified`, never a quiet pass:

```rust
use capant::*;

let id = |s: &str| CapabilityId::new(s).unwrap();
let fs = Provider::new("fs", vec![Surface::new("fs", "1", Config::new())]).unwrap();
let state = |row: Row, now| {
    let ctx = Context {
        policy: Policy { max_age_secs: Some(3600), ..Policy::default() }, // evidence older than an hour is stale
        ..Context::new(now, Config::new())
    };
    resolve(&Matrix::from_rows(vec![row]), &fs, &id("kv.get"), &ctx, false).state.to_string()
};

let claimed = Row::capability(id("kv.get"), "fs", "1", State::Yes); // says yes, shows nothing
assert_eq!(state(claimed, 10_000), "unverified (no evidence)");

let probe = || Evidence::probe("kv::get").at(1_000);
let old = Row::capability(id("kv.get"), "fs", "1", State::Yes).evidence(probe());
assert_eq!(state(old, 10_000), "unverified (stale)"); // probed 9000 s ago
let fresh = Row::capability(id("kv.get"), "fs", "1", State::Yes).evidence(probe());
assert_eq!(state(fresh, 2_000), "yes");
```

`resolve` returns a `Resolved` whose public fields are `state`, `inherited`, `evidence` and `elsewhere` (the struct is `#[non_exhaustive]`, so more may be added; `inherited` is a `bool`, true when a `yes` rests only on carried-over rows, and `elsewhere` is a `Vec<Surface>` that is filled only when no row matched, as a hint of where the capability is recorded under another version or config; those rows grant nothing); a `Row` has public fields too (`subject_kind`, `subject` (the capability, a `CapabilityId`), `backend`, `version`, `config`, `state`, `evidence` (an `Evidence`), `note` (a `String`), `metadata` and `extra`), and `Evidence` has `probe`, `tool_version`, `environment` (a `Config`), `probed_at` (an `Option<i64>` of seconds) and `inherited_from` (an `Option<Config>`, set with `Evidence::inherited_from(config)`), so a row can be read directly. Types worth knowing: `write(&Matrix)` returns a `String`; `Evidence::probe` is an `Option<String>`; `time::format(secs)` takes an `i64` and returns the `YYYY-MM-DDTHH:MM:SSZ` text; `Provider` is `Clone`; `eval.check(id)` returns `Result<&Entry, CheckError>`; a `yes` row counts here only if every fact in its `environment` is also in the context's environment with the same value (the empty config holds in everything), otherwise it resolves to `unverified (other environment)`; an inherited row is made by hand with `Evidence::probe("p").inherited_from(config)`, where `config` is the environment it was carried over from: for a matching `yes` row, `resolve` returns `yes` with `inherited` true when `config` holds in the context's environment or `allow_inherited` is true, and `unverified (other environment)` with `inherited` false otherwise (an empty `config` names nothing, so it always needs `allow_inherited`); once an origin is recorded the row's own `environment` is not consulted, a matching `no` row for the same provider and capability still wins, and a `max_age_secs` window still turns a row with no `probed_at` into `unverified (stale)`; `resolve(&Matrix, &Provider, &CapabilityId, &Context, allow_inherited: bool)` is the full call, and the examples pass `false`. A row built with `Evidence::probe(..).at(t)` writes its `probed_at` column. `Row`, `Evidence`, `Resolved` and `Report` all implement `Debug`, and `Report::is_ok()` is public. A probe that panics gives the in-memory state `unverified (probe panicked)`, which a written file stores as `enabled` = `no` with the reason `UNVERIFIED: probe panicked` (it reads back as unverified) (its panic message still prints to stderr); in a trial, `check` of that file against a fresh run that panicked the same way returned ok, since both sides were unverified.

To read rows back, `Matrix::rows()` returns `&[Row]`, and each `Row` field is public:

```rust
use capant::*;

let id = CapabilityId::new("kv.get").unwrap();
let matrix = Matrix::from_rows(vec![Row::capability(id, "mem", "1", State::Yes)]);
assert_eq!(matrix.rows().len(), 1);
assert_eq!(matrix.rows()[0].backend, "mem");
assert_eq!(matrix.rows()[0].state, State::Yes);
assert_eq!(matrix.rows()[0].subject.to_string(), "kv.get");
assert_eq!(matrix.rows()[0].evidence.probed_at, None);
```

A `Config` (the facts a row holds under, such as `mode=fast`) is built with `Config::new().with("mode", "fast")`, which takes the config and returns a `Result<Config, ConfigError>`; read it with `get("mode")`, which returns an `Option<&str>`, and `is_empty()`; it prints sorted by key as `key=value` pairs joined by `;`. `with` refuses a fact it could not write back, and the `ConfigError` text is, for example, `config fact "bad;key=v" cannot be written as key=value text`. `iter()` lists the facts as `(key, value)` pairs of `&str`, in that same sorted order, each key once (`with` replaces a value, and `parse` rejects a repeated key); an empty config yields nothing. A value may contain `=`, but a `;`, tab or line break in a value, or a key that is empty or holds `=`, `;`, a tab or a line break, does not read back from the `key=value;key=value` text: `with(key, value)` returns `Err(ConfigError::Unwritable(..))` for such a fact, so every config built with `new` and `with` reads back as itself through `Config::parse`. `CapabilityId` and `Config` both implement `Display`, so `to_string()` works on them. The builders chain by value (`with` takes the config and returns a new one, so clone first to keep the original if a call may be refused): `Row::capability(..)` returns a `Row`, and `.config(Config)` and `.evidence(Evidence)` each take it and return it, as `Evidence::probe(..).at(secs)` does:

```rust
use capant::*;

let config = Config::new().with("mode", "fast").unwrap().with("arch", "x86_64").unwrap();
assert_eq!(config.get("mode"), Some("fast"));
assert_eq!(config.get("nope"), None);
assert!(!config.is_empty() && Config::new().is_empty());
assert_eq!(config.to_string(), "arch=x86_64;mode=fast");
let pairs: Vec<(&str, &str)> = config.iter().collect();
assert_eq!(pairs, vec![("arch", "x86_64"), ("mode", "fast")]);
assert_eq!(Config::new().iter().count(), 0);
assert!(Config::new().with("list", "a;b").is_err());
assert_eq!(Config::parse(&config.to_string()), Ok(config.clone()));
```

In a written file a column such as `probed_at` is present when any row has a value for it, and a row without one has an empty cell there.

A state is `State::Yes`, `State::No(Reason)` or `State::Unverified(Why)`. A `Reason` is `Missing`, `Wrong` or `Other(String)` (any free text), so a hand-written "no" is `State::No(Reason::Missing)` or `State::No(Reason::Other("timed out".to_string()))`, and it prints as `no (missing)` or `no (timed out)`:

```rust
use capant::*;

assert_eq!(State::No(Reason::Missing).to_string(), "no (missing)");
assert_eq!(State::No(Reason::Other("timed out".to_string())).to_string(), "no (timed out)");
```

Times are whole seconds since 1970-01-01 UTC: `Context::new(now, ..)`, `Evidence::at(secs)` and the `probed_at` column all use them, and a file writes them as `YYYY-MM-DDTHH:MM:SSZ`. So a small number such as `1_000` is written `1970-01-01T00:16:40Z`; use real clock seconds in real use.

Needs come in two kinds. `Need::new(required)` must all be `yes`; `.prefer(preferred)` only orders the providers that qualify, most important first, and never excludes one. `satisfying()` lists the qualifying providers best first, and `check(name)` explains a rejected one:

```rust
use capant::*;

let id = |s: &str| CapabilityId::new(s).unwrap();
let provider = |name: &str| Provider::new(name, vec![Surface::new(name, "1", Config::new())]).unwrap();
let proven = |cap: &str, backend: &str| {
    Row::capability(id(cap), backend, "1", State::Yes).evidence(Evidence::probe("probe"))
};

let matrix = Matrix::from_rows(vec![
    proven("kv.get", "files"), proven("kv.atomic_replace", "files"),
    proven("kv.get", "sqlite"), proven("kv.atomic_replace", "sqlite"), proven("kv.fast_scan", "sqlite"),
    proven("kv.get", "mem"),
    Row::capability(id("kv.atomic_replace"), "mem", "1", State::Yes), // claimed, never probed
]);
let need = Need::new(vec![id("kv.get"), id("kv.atomic_replace")]).prefer(vec![id("kv.fast_scan")]);
let providers = [provider("files"), provider("sqlite"), provider("mem")];
let eval = evaluate(&providers, &need, &matrix, &Context::new(0, Config::new())).unwrap();

// `sqlite` is listed after `files` in the table, but it has the preferred capability, so it ranks first.
assert_eq!(eval.satisfying().map(|e| e.provider.as_str()).collect::<Vec<_>>(), ["sqlite", "files"]);
let why = eval.check("mem").unwrap_err().to_string();
assert!(why.contains("kv.atomic_replace [unverified (no evidence)]"), "{why}");
```

Reading the file back is `parse`. `entries()` is a slice of every provider, qualifying ones first; `rejected()` and `satisfying()` are iterators over the same `Entry` values (so `.count()`, not `.len()`). Each `Entry` has `provider` (the id, a `String`), `satisfies` (a `bool`) and `outcomes`, and `explain()` gives one line per outcome as a `Vec<String>`. A line is `id: state`, then ` [inherited]` for an inherited row, then the evidence in parentheses if there is any, then a bracketed hint when the capability is recorded under another version or config, for example `kv.ttl: yes (probe kv::kv.ttl, at 1700000000)`. A `no row` rejection also says when that capability is recorded for the same backend under another version or config:

```rust
use capant::*;

// In your project: `std::fs::read_to_string("capabilities/matrix.tsv")`.
let matrix = Matrix::from_rows(vec![
    Row::capability(CapabilityId::new("kv.get").unwrap(), "mem", "1", State::Yes).evidence(Evidence::probe("kv::get")),
    Row::capability(CapabilityId::new("kv.get").unwrap(), "fs", "1", State::No(Reason::Missing)),
]);
let text = write(&matrix);

let parsed = parse(&text).unwrap(); // `Parsed`; a damaged file is a `ParseError`
assert!(parsed.warnings.is_empty()); // duplicate rows are reported here

let provider = |name: &str| Provider::new(name, vec![Surface::new(name, "1", Config::new())]).unwrap();
let need = Need::new(vec![CapabilityId::new("kv.get").unwrap()]);
let eval = evaluate(&[provider("mem"), provider("fs")], &need, &parsed.matrix, &Context::new(0, Config::new())).unwrap();

let rejected: Vec<String> = eval
    .entries()
    .iter()
    .filter(|e| !e.satisfies)
    .map(|e| eval.check(&e.provider).unwrap_err().to_string())
    .collect();
assert_eq!(rejected.len(), 1);
assert!(rejected[0].contains("kv.get"), "{}", rejected[0]);
```

Matrices also live in a plain text file, so a reviewer can read what each backend is claimed to do and CI can fail when the file drifts. You supply a `Prober` that runs one real check per provider and capability (`Provider::id()` is a `&str`); `generate` runs it, `write` makes the file, and `check` compares a committed file with a fresh run:

```rust
use capant::*;

struct Probes;
impl Prober for Probes {
    fn can_probe(&self, _p: &Provider) -> bool { true }
    fn probe(&self, p: &Provider, cap: &CapabilityId, _ctx: &Context) -> Outcome {
        let proof = Evidence::probe(format!("{}::{}", p.id(), cap.as_str()));
        match cap.as_str() {
            "kv.get" => Outcome::Pass(proof),
            "kv.ttl" => Outcome::Fail { reason: Reason::Missing, evidence: proof },
            // Nothing to try yet: written as `enabled=no`, reason `no probe for this capability yet`.
            _ => Outcome::Unverified { why: Why::Untested, evidence: Evidence::default() },
        }
    }
}

let id = |s: &str| CapabilityId::new(s).unwrap();
let providers = [Provider::new("mem", vec![Surface::new("mem", "1", Config::new())]).unwrap()];
let caps = [id("kv.get"), id("kv.ttl"), id("kv.watch")];
let policy = Policy { max_age_secs: Some(3600), ..Policy::default() };
let at = |now| Context { policy: policy.clone(), ..Context::new(now, Config::new()) };

// Commit this text (create `capabilities/` first, then `std::fs::write("capabilities/matrix.tsv", &committed)`).
// The fourth argument of `generate` is the committed matrix, used below; the first run has none.
let committed = write(&generate(&providers, &caps, &Probes, &Matrix::new(), &at(1_000)));

// CI: probe again and compare. Same moment: ok.
let fresh = generate(&providers, &caps, &Probes, &Matrix::new(), &at(1_000));
assert!(check(&committed, &fresh, &at(1_000)).is_ok());

// `yes` rows older than `max_age_secs` are listed in `stale` and fail the check, so re-probe and re-commit.
let later = at(1_000 + 7_200);
let fresh = generate(&providers, &caps, &Probes, &Matrix::new(), &later);
let report = check(&committed, &fresh, &later);
assert!(!report.is_ok() && !report.stale.is_empty());
```

About that example:

- `now` is a `Timestamp`, which is `i64` seconds since the epoch. The fixed numbers stand in for the current time: take it from `std::time::SystemTime` and convert it to `i64`.
- The minimum Rust version is the `rust-version` in `Cargo.toml` (1.88; the crate is edition 2024).
- A `Config` is a map of text keys to text values: `Config::new().with("mode", "fast").unwrap()`. Put one on a `Surface` (the third argument of `Surface::new`) or on a row with `Row::capability(..).config(c)`. A backend's version is the second argument of `Surface::new` and the third of `Row::capability`.
- To turn the `probed_at` text of a row into a `Timestamp` use `capant::time::parse("2026-01-02T03:04:05Z")` (`None` for any other form); `capant::time::format` goes the other way.
- A probe that panics is recorded as `unverified (probe panicked)` and `generate` carries on. The panic's own message still goes to standard error, as for any panic. `report.stale` is a `Vec<String>`, one line per stale row, written `<capability> on <backend>` (for example `kv.get on mem`).
- Types a reader looks for: `Matrix`, `Row` and `Report` are `Debug`, `Clone` and `PartialEq` (so two matrices compare with `==`), and every field of a `Report` prints with `{:?}`; `ConfigError`, `ParseError`, `IdError` and the errors `evaluate` and `check(name)` return all implement `Display` and `std::error::Error`; `Row` fields are `subject_kind: String`, `backend: String`, `version: String`, `config: Config`, `metadata: Config` and `extra: BTreeMap<String, String>`; `Entry::outcomes` is a `Vec<NeedOutcome>` (required first, in need order, then preferred); `Timestamp` is exported and is `i64`. A row's `config` is the backend's own settings it holds under (such as `mode=fast`); `Evidence::environment` and `Context::environment` are the machine facts a probe ran in (such as `os=linux`). The lines of a `Report`'s `missing` and `unexpected` are whole file lines with the `probed_at` cell left out, because that column is not compared (see `docs/REFERENCE.md`): after its prefix, a `missing` or `unexpected` line is the row exactly as `write` writes it with no time (nine cells separated by tabs, no `probed_at` cell).
- Small signatures: `Matrix::new()` and `matrix.push(row)` (takes `&mut self`, returns nothing); `Config` is `Clone`, and `Config::with` takes the config and returns a `Result` of it; `generate(&[Provider], &[CapabilityId], &dyn Prober, committed: &Matrix, &Context)` returns a `Matrix` (pass `&Matrix::new()` for no committed matrix); `check(committed_text: &str, fresh: &Matrix, &ctx)` returns a `Report`; the `warnings` of `parse` are `Warning` values that implement `Display` (`line 3: duplicate row <key>`, the same text a `Report` line carries after `warnings (committed file): `), and a duplicate is two rows with the same kind, subject, backend, version and config. `Why` (the cause behind `unverified`, `#[non_exhaustive]`, with `Display`) has these variants: `Stale`, `OtherEnvironment`, `NoEvidence`, `NoControl`, `NotSetUp`, `Untested`, `Other(String)`, `NoRow`. Their `Display` words: `NoRow` prints `no row`, `NoEvidence` prints `no evidence`, `Stale` prints `stale`, `OtherEnvironment` prints `other environment`, `NoControl` prints `no control`, `NotSetUp` prints `not set up`, `Untested` prints `untested`, and `Other(String)` prints its text. `evaluate` returns `Result<Evaluation, DuplicateProvider>` (both types are exported, so a function can name them), and `satisfying()` and `rejected()` yield `&Entry`. `satisfying_or_unmet()` returns `Result<Vec<&Entry>, Unmet>`: the satisfying entries best first, or an `Unmet` (it implements `Display` and `std::error::Error`) naming what each provider lacks. A refused committed file reports only its `parse_error` line: nothing is compared, so there is no `missing`, `unexpected` or `reordered` line.
- `can_probe` returning `false` means this machine cannot reach that provider. `generate` then keeps its rows from the committed matrix if there is exactly one per capability and every `yes` names its probe (a kept `yes` is marked inherited, and is not verified by this run; a kept `no` stays a plain `no` and is not inherited). Otherwise its rows are `unverified (not set up)`.
- In the file an unverified row has `enabled` = `no` and a `reason` starting `UNVERIFIED:` (or reading `no probe for this capability yet`); it reads back as unverified, not as `no`.
- Printing a `Report` (`{report}`) gives one line per problem (joined by a newline, no trailing one), each starting with the field's name, or `ok` (a matrix whose rows are all `unverified (not set up)` also passes, because `check` only compares the file with a fresh run). `parse_error` and `warnings` are about the committed file; `missing` lines are in the fresh run but not in the committed file, `unexpected` lines the reverse; `reordered` is the same lines in another order (`reordered` prints only when nothing is missing and nothing is unexpected, so a mix of a missing line, an unexpected line and a swap shows no `reordered` line; a duplicated row in the committed file keeps both lines, so it prints its warning and also `reordered`); `stale` is committed `yes` rows that are too old; `carried` is inherited rows, listed for review only: never a failure and not printed. `probed_at` is not compared between the file and the fresh run (`stale` is judged separately, from the file's own `probed_at`). The exact prefixes are `parse_error (committed file refused): `, `warnings (committed file): `, `missing (in the fresh run, not in the committed file): `, `unexpected (in the committed file, not in the fresh run): `, `reordered: same lines as the fresh run, in another order` (the whole line) and `stale (committed yes): `; the key in a duplicate warning is the subject kind, the subject in backticks, `on`, the backend in backticks, the version and the config in square brackets, as in ``line 3: duplicate row capability `kv.get` on `a` 1 []``. Failing the job is yours: exit non-zero when `!report.is_ok()`.

The matrix file is tab-separated text: a header line, then one row per provider and capability, in the order of the providers and capabilities you gave `generate`. The nine columns are `subject_kind subject backend version config enabled reason metadata note`; the first line of `write`'s text is the header, the nine required column names joined by tabs (plus the optional ones named below when a row uses them), and every line, the header included, ends with a line feed (`\n`, never `\r\n`), so the text ends with a newline; `probed_at`, `tool_version`, `environment` and `inherited_from` are optional (`probed_at` is written as `YYYY-MM-DDTHH:MM:SSZ`, UTC; `generate` sets `probed_at` to the `Context`'s time where the probe left it empty; `write` adds a column only when some row has a value for it), and unknown columns are kept. `generate` returns a `Matrix`, `write` turns it into text, and `check` takes the committed text, a fresh `Matrix` and the `Context` again. A hand-written file is a header line (the nine names above, separated by tabs) and rows like these (fields separated by one tab each; `<TAB>` stands for a tab here, and an empty field is just two tabs in a row):

```text
capability<TAB>kv.get<TAB>mem<TAB>1<TAB><TAB>yes<TAB><TAB>probe=kv::get<TAB>
capability<TAB>kv.get<TAB>fs<TAB>1<TAB><TAB>no<TAB>missing<TAB><TAB>
```

The probe that earns a `yes` goes in `metadata` as `probe=<id>`; without it the row reads back as `unverified (no evidence)`. `config` and `metadata` are `key=value` pairs joined by `;` (empty means none). A `no` row's `reason` is `missing`, `wrong`, or any other text (kept as given). `parse` returns a `Parsed` with `.matrix` and `.warnings`.

`parse` refuses a file with no header, a missing required column, a row with the wrong number of fields, an `enabled` that is not `yes` or `no`, or a bad capability id, with a `ParseError` that names the line. For a wrong field count the text is `line 2: expected 9 fields, found 3` (the line, then the counts).

Every error and warning text, from real input (the variant, its exact text, and the input that produces it; a test fails if one is missing here or a variant has no row). The text inside the double backticks is the whole message as this version prints it (a test pins each one; the enums are `#[non_exhaustive]`, so a later version may add variants):

| Variant | Exact text | Input |
| --- | --- | --- |
| `ConfigError::BadPair` | `` config piece "mode" is not key=value `` | `Config::parse("mode")` (a piece with no `=`, or an empty key) |
| `ConfigError::Unwritable` | `` config fact "bad;key=v" cannot be written as key=value text `` | `Config::new().with("bad;key", "v")` (an empty key, a key holding `=`, or a key or value holding `;`, a tab or a line break) |
| `ConfigError::DuplicateKey` | `` config key "a" appears twice `` | `Config::parse("a=1;a=2")` |
| `IdError::Empty` | `` capability id is empty `` | `CapabilityId::new("")` |
| `IdError::BadChar` | `` capability id has a character outside a-z 0-9 _ . : - at byte 0 `` | `CapabilityId::new("KV")` (the byte offset of the first bad character) |
| `IdError::BadDot` | `` capability id has a leading, trailing or doubled '.' `` | `CapabilityId::new("kv..get")` (also a leading or trailing `.`) |
| `ParseError::NoHeader` | `` matrix has no header line `` | `parse("")` |
| `ParseError::MissingColumn` | `` matrix header lacks column "backend" `` | a header with only `subject_kind` and `subject`; names the first required column absent |
| `ParseError::DuplicateColumn` | `` matrix header names column "note" twice `` | the nine columns then `note` again |
| `ParseError::FieldCount` | `` line 2: expected 9 fields, found 3 `` | a data row with 3 fields under the nine-column header (the line, header width, row width) |
| `ParseError::BadId` | `` line 2: subject: capability id has a character outside a-z 0-9 _ . : - at byte 0 `` | subject `KV` on line 2 (then the `IdError` text) |
| `ParseError::BadEnabled` | `` line 2: `enabled` must be yes or no, found "maybe" `` | `enabled` is `maybe` |
| `ParseError::ReasonMismatch` | `` line 2: a `no` row needs a reason and a `yes` row must not have one `` | `enabled` is `no` with an empty `reason` (or `yes` with one) |
| `ParseError::BadConfig` | `` line 2: config: config piece "mode" is not key=value `` | `config` is `mode` (the column name, then the `ConfigError` text; `metadata` too) |
| `ParseError::BadTimestamp` | `` line 2: probed_at "yesterday" is not YYYY-MM-DDTHH:MM:SSZ `` | a `probed_at` column holding `yesterday` |
| `Warning::Duplicate` | `` line 3: duplicate row capability `kv.get` on `a` 1 [] `` | the same row twice in a committed file; the line is the second one |
| `CheckError::Unknown` | `` no provider named `zz` is registered `` | `eval.check("zz")` with no provider `zz` |
| `CheckError::Rejected` | `` provider `b` is not certified for: kv.get [unverified (no row)] `` | `eval.check("b")` for a provider that does not satisfy the need (then each missing capability and its state) |
| `Unmet` | `` no provider satisfies the need: [a: kv.get unverified(no row)] [b: kv.get unverified(no row)] `` | `satisfying_or_unmet()` when no provider satisfies the need (one bracket per provider) |
| `Unmet (no provider)` | `` no provider is registered `` | `satisfying_or_unmet()` on an empty provider table |
| `NoSurface` | `` provider `p` has no surface `` | `Provider::new("p", vec![])` |
| `DuplicateProvider` | `` two providers are named `a` `` | `evaluate` over a table with two providers named `a` |

In a checkout of the repository (https://github.com/ThinkersJournal/capant; the paths below are in it, and the downloaded crate source carries `examples/` too, but `cargo add` does not unpack it), `cargo run --example select` shows a whole selection from a matrix file, with the reasons for each rejection. `docs/COMPATIBILITY.md` says what an upgrade may change, and `docs/THREAT-NOTE-MATRIX.md` what a matrix file is trusted for.

`docs/CI-CHECK.md` turns this into a runnable CI check with its GitHub Actions workflow; `docs/DESIGN.md` has the file format and the reasoning.

In the repository only (not in the crate): `tools/coverage_check.py` reads a capability graph and tests that every file a built or partial row cites still exists at the commit the row names and at `origin/main`; `python -m unittest discover -s tools` runs its tests, which include a graph with one dead path that must fail.

Status: early release (before 1.0); the API may still change before 1.0. The newest version on crates.io may be older than this README; the first example is compiled and run by `cargo test`. See `ROADMAP.md`.

Part of the ant family of shared building blocks. Licensed under MIT OR Apache-2.0.
