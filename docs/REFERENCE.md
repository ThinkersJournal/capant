# Reference: `Why`, `Outcome`, the stale-line order and the `Prober` bounds

Every row below is a compile-checked `assert_eq!` (the crate runs this page as a doctest), so a wrong cell fails the build (this page ships in the crate from 0.1.41). The README is the tutorial; this page is the look-up table a reader asked for.

## `Why`: what an `unverified (..)` says

| Variant | Prints as | When it occurs |
|---|---|---|
| `NoRow` | `no row` | `resolve` finds no row for this provider and capability |
| `NoEvidence` | `no evidence` | a `yes` row names no probe, or a probe returned `Pass` without naming itself |
| `Stale` | `stale` | a `yes` row is older than `Policy::max_age_secs`, or the tool version it recorded (`Evidence::tool_version`) differs from `Context::tool_versions[probe id]` (checked unless `Policy::require_tool_version_match` is `false`; a version recorded on one side only is not compared) |
| `OtherEnvironment` | `other environment` | a `yes` row was probed where the context's environment does not hold (some fact the row was probed under is missing from the context or has another value; extra facts in the context are fine, and a row probed under no facts holds anywhere), and is not inherited |
| `NoControl` | `no control` | only when a probe returns it: its positive control failed |
| `NotSetUp` | `not set up` | `generate` could not reach the provider and has no whole committed rows for it |
| `Untested` | `untested` | only when a probe returns it: no probe exists yet |
| `Other(text)` | the text | a probe's own cause, and `probe panicked` for a panic |

```rust
use capant::*;

let id = |s: &str| CapabilityId::new(s).unwrap();
let provider = Provider::new("mem", vec![Surface::new("mem", "1", Config::new())]).unwrap();
let linux = Config::new().with("os", "linux").unwrap();
let ctx = Context::new(10_000, linux.clone());
let state = |m: &Matrix, ctx: &Context| resolve(m, &provider, &id("kv.get"), ctx, false).state;
let yes_row = |ev: Evidence| {
    Row::capability(id("kv.get"), "mem", "1", State::Yes).evidence(ev)
};

// NoRow
assert_eq!(state(&Matrix::new(), &ctx), State::Unverified(Why::NoRow));
assert_eq!(Why::NoRow.to_string(), "no row");

// NoEvidence: a yes with no probe id
let m = Matrix::from_rows(vec![yes_row(Evidence::default())]);
assert_eq!(state(&m, &ctx), State::Unverified(Why::NoEvidence));
assert_eq!(Why::NoEvidence.to_string(), "no evidence");

// Stale: probed at 1_000, now 10_000, window 600 seconds
let probed = Evidence::probe("p").environment(linux.clone()).at(1_000);
let m = Matrix::from_rows(vec![yes_row(probed.clone())]);
let mut aged = ctx.clone();
aged.policy.max_age_secs = Some(600);
assert_eq!(state(&m, &aged), State::Unverified(Why::Stale));
assert_eq!(state(&m, &ctx), State::Yes); // control: no window, never stale
assert_eq!(Why::Stale.to_string(), "stale");

// Stale by tool version: the row recorded probe `p` at version 2, the context now has 3
let versioned = Evidence::probe("p").environment(linux.clone()).tool_version("2");
let m = Matrix::from_rows(vec![yes_row(versioned)]);
let mut newer = ctx.clone();
newer.tool_versions.insert("p".to_string(), "3".to_string());
assert_eq!(state(&m, &newer), State::Unverified(Why::Stale));
let mut same = ctx.clone();
same.tool_versions.insert("p".to_string(), "2".to_string());
assert_eq!(state(&m, &same), State::Yes); // control: the same version
assert_eq!(state(&m, &ctx), State::Yes); // control: no version on the context side
newer.policy.require_tool_version_match = false;
assert_eq!(state(&m, &newer), State::Yes); // control: the check switched off

// OtherEnvironment: probed on linux, asked on windows
let windows = Context::new(10_000, Config::new().with("os", "windows").unwrap());
assert_eq!(state(&m, &windows), State::Unverified(Why::OtherEnvironment));
assert_eq!(Why::OtherEnvironment.to_string(), "other environment");
// "does not hold" is a subset test: every fact the row was probed under must be in the context, same value
let both = Context::new(10_000, Config::new().with("os", "linux").unwrap().with("arch", "x86_64").unwrap());
assert_eq!(state(&m, &both), State::Yes); // control: extra facts in the context do not matter
let anywhere = Matrix::from_rows(vec![yes_row(Evidence::probe("p").at(1_000))]);
assert_eq!(state(&anywhere, &windows), State::Yes); // control: a row probed under no facts holds anywhere

// The rest print as their text.
assert_eq!(Why::NoControl.to_string(), "no control");
assert_eq!(Why::NotSetUp.to_string(), "not set up");
assert_eq!(Why::Untested.to_string(), "untested");
assert_eq!(Why::Other("timed out".into()).to_string(), "timed out");
assert_eq!(State::Unverified(Why::Other("timed out".into())).to_string(), "unverified (timed out)");
```

## `Outcome`: what a probe may return, and the row `generate` writes

| Outcome | Row state | Notes |
|---|---|---|
| `Pass(evidence)` with a probe id | `yes` | stamped with the context's time and environment |
| `Pass(evidence)` without a probe id | `unverified (no evidence)` | a pass that names nothing proves nothing |
| `Fail { reason, evidence }` | `no (reason)` | stamped like a pass |
| `Unverified { why, evidence }` | `unverified (why)` | kept as given |
| a panic in the probe | `unverified (probe panicked)` | `generate` carries on with the next row |
| `can_probe` false, and the committed matrix has no whole rows for the provider (exactly one row per capability, and every `yes` names its probe) | `unverified (not set up)` | every capability of that provider |

```rust
use capant::*;

struct Table;
impl Prober for Table {
    fn can_probe(&self, p: &Provider) -> bool { p.id() != "away" }
    fn probe(&self, _: &Provider, cap: &CapabilityId, _: &Context) -> Outcome {
        match cap.to_string().as_str() {
            "a.pass" => Outcome::Pass(Evidence::probe("p::a")),
            "a.bare" => Outcome::Pass(Evidence::default()),
            "a.fail" => Outcome::Fail { reason: Reason::Wrong, evidence: Evidence::probe("p::f") },
            "a.skip" => Outcome::Unverified { why: Why::NoControl, evidence: Evidence::default() },
            "a.untested" => Outcome::Unverified { why: Why::Untested, evidence: Evidence::default() },
            "a.other" => Outcome::Unverified { why: Why::Other("timed out".into()), evidence: Evidence::default() },
            "a.failother" => Outcome::Fail { reason: Reason::Other("disk full".into()), evidence: Evidence::probe("p::f") },
            "a.failmissing" => Outcome::Fail { reason: Reason::Missing, evidence: Evidence::default() },
            _ => panic!("a probe bug"),
        }
    }
}

let id = |s: &str| CapabilityId::new(s).unwrap();
let surface = |n: &str| Provider::new(n, vec![Surface::new(n, "1", Config::new())]).unwrap();
let caps: Vec<_> = ["a.pass", "a.bare", "a.fail", "a.skip", "a.untested", "a.other", "a.failother", "a.failmissing", "a.boom"].map(id).into();
let m = generate(&[surface("here"), surface("away")], &caps, &Table, &Matrix::new(), &Context::new(500, Config::new()));
let text = |backend: &str, cap: &str| {
    m.rows().iter().find(|r| r.backend == backend && r.subject == id(cap)).unwrap().state.to_string()
};
assert_eq!(text("here", "a.pass"), "yes");
assert_eq!(text("here", "a.bare"), "unverified (no evidence)");
assert_eq!(text("here", "a.fail"), "no (wrong)");
assert_eq!(text("here", "a.skip"), "unverified (no control)");
assert_eq!(text("here", "a.boom"), "unverified (probe panicked)");
assert_eq!(text("away", "a.pass"), "unverified (not set up)");
// stamped: the pass carries the context's time
let pass = m.rows().iter().find(|r| r.backend == "here" && r.subject == id("a.pass")).unwrap();
assert_eq!(pass.evidence.probed_at, Some(500));
// what the file holds for each: the `enabled` and `reason` cells, then the `metadata` cell
let file = write(&m);
let cells = |backend: &str, cap: &str| -> Vec<String> {
    let line = file.lines().find(|l| l.starts_with(&format!("capability\t{cap}\t{backend}\t"))).unwrap();
    line.split('\t').skip(5).take(3).map(String::from).collect()
};
assert_eq!(cells("here", "a.pass"), ["yes", "", "probe=p::a"]);
assert_eq!(cells("here", "a.bare"), ["no", "UNVERIFIED: no evidence", ""]);
assert_eq!(cells("here", "a.fail"), ["no", "wrong", "probe=p::f"]);
assert_eq!(cells("here", "a.failmissing"), ["no", "missing", ""]);
assert_eq!(cells("here", "a.failother"), ["no", "disk full", "probe=p::f"]);
assert_eq!(cells("here", "a.skip"), ["no", "UNVERIFIED: no control", ""]);
assert_eq!(cells("here", "a.untested"), ["no", "no probe for this capability yet", ""]);
assert_eq!(cells("here", "a.other"), ["no", "UNVERIFIED: timed out", ""]);
assert_eq!(cells("here", "a.boom"), ["no", "UNVERIFIED: probe panicked", ""]);
assert_eq!(cells("away", "a.pass"), ["no", "UNVERIFIED: not set up", ""]);
```

In the file every one of these is `enabled` = `no` except a `yes`; a `Fail` keeps its reason text as given (`wrong`, `missing`, or any other text), and every `unverified` row's reason starts `UNVERIFIED:`, except `untested`, which reads `no probe for this capability yet`. All of them read back as the state they were written from.

## The order of `report.stale`

Staleness is judged on the committed file alone, from each row's own `probed_at` (the fresh run is not consulted, and `check` does not compare `probed_at` between the two). One line per stale committed `yes`, in the order the rows stand in the committed file: the order `generate` wrote them, which is the providers in the order given, then the capabilities in the order given.

```rust
use capant::*;

let id = |s: &str| CapabilityId::new(s).unwrap();
let surface = |n: &str| Provider::new(n, vec![Surface::new(n, "1", Config::new())]).unwrap();
struct Yes;
impl Prober for Yes {
    fn can_probe(&self, _: &Provider) -> bool { true }
    fn probe(&self, _: &Provider, _: &CapabilityId, _: &Context) -> Outcome { Outcome::Pass(Evidence::probe("p")) }
}
let table = [surface("zeta"), surface("alpha")];
let caps = [id("k.b"), id("k.a")];
let then = Context::new(0, Config::new());
let committed = write(&generate(&table, &caps, &Yes, &Matrix::new(), &then));
let mut later = Context::new(100_000, Config::new());
later.policy.max_age_secs = Some(60);
let fresh = generate(&table, &caps, &Yes, &Matrix::new(), &later);
let report = check(&committed, &fresh, &later);
assert_eq!(report.stale, ["k.b on zeta", "k.a on zeta", "k.b on alpha", "k.a on alpha"]);
```

## `Prober` bounds

`Prober` has no `Send`, `Sync` or `UnwindSafe` bound: `generate` takes `&dyn Prober` and runs it on the calling thread, catching a panic with `AssertUnwindSafe`. A prober may hold an `Rc` or a `Cell`, and a panic in it leaves nothing the crate reads afterwards. The test: this compiles and runs, though `Rc<Cell<_>>` is neither `Send` nor `UnwindSafe`.

```rust
use capant::*;
use std::{cell::Cell, rc::Rc};

struct Counting(Rc<Cell<u32>>);
impl Prober for Counting {
    fn can_probe(&self, _: &Provider) -> bool { true }
    fn probe(&self, _: &Provider, _: &CapabilityId, _: &Context) -> Outcome {
        self.0.set(self.0.get() + 1);
        if self.0.get() == 2 { panic!("second probe fails"); }
        Outcome::Pass(Evidence::probe("p"))
    }
}
fn needs_send<T: Send>(_: &T) {}
let calls = Rc::new(Cell::new(0));
let prober = Counting(calls.clone());
// needs_send(&prober); // would not compile: the bound is not required
let table = [Provider::new("m", vec![Surface::new("m", "1", Config::new())]).unwrap()];
let caps = [CapabilityId::new("a.x").unwrap(), CapabilityId::new("a.y").unwrap(), CapabilityId::new("a.z").unwrap()];
let m = generate(&table, &caps, &prober, &Matrix::new(), &Context::new(0, Config::new()));
let states: Vec<String> = m.rows().iter().map(|r| r.state.to_string()).collect();
assert_eq!(states, ["yes", "unverified (probe panicked)", "yes"]);
assert_eq!(calls.get(), 3);
let _ = needs_send::<u8>;
// `generate` probes every row whenever `can_probe` is true, even when the committed matrix already holds a `yes` for it:
let _ = generate(&table, &caps, &prober, &m, &Context::new(0, Config::new()));
assert_eq!(calls.get(), 6);
```

The committed matrix is read only for a provider whose `can_probe` is false. `Evidence::environment(config)` takes a `Config`; `Evidence::at(secs)` takes an `i64`.

## Report lines and error text

`report.missing` and `report.unexpected` hold whole file lines (the tab-separated row text); `{report}` prefixes each with what it is. A panic on one side only is a difference, not a pass. The error types print through `Display`.

```rust
use capant::*;

struct P(bool);
impl Prober for P {
    fn can_probe(&self, _: &Provider) -> bool { true }
    fn probe(&self, _: &Provider, _: &CapabilityId, _: &Context) -> Outcome {
        assert!(!self.0, "boom");
        Outcome::Pass(Evidence::probe("p"))
    }
}
let table = [Provider::new("m", vec![Surface::new("m", "1", Config::new())]).unwrap()];
let caps = [CapabilityId::new("kv.get").unwrap()];
let ctx = Context::new(0, Config::new());
let committed = write(&generate(&table, &caps, &P(true), &Matrix::new(), &ctx));
let fresh = generate(&table, &caps, &P(false), &Matrix::new(), &ctx);
let report = check(&committed, &fresh, &ctx);
assert!(!report.is_ok());
assert_eq!(report.missing.len(), 1);
assert_eq!(report.unexpected.len(), 1);
assert!(report.missing[0].starts_with("capability\tkv.get\tm\t1\t"), "{:?}", report.missing);
assert!(report.unexpected[0].contains("UNVERIFIED: probe panicked"), "{:?}", report.unexpected);
let printed = report.to_string();
assert!(printed.lines().next().unwrap().starts_with("missing (in the fresh run, not in the committed file): capability\tkv.get"), "{printed}");

// Error text: `Display` works on each.
let e = Config::new().with("k", "a;b").unwrap_err();
assert!(!e.to_string().is_empty());
let bad = committed.replace("\tno\t", "\tmaybe\t");
let err = parse(&bad).unwrap_err();
assert!(err.to_string().starts_with("line 2"), "{err}");
```

## Inherited rows, ranking and `is_ok`

`allow_inherited` (the last argument of `resolve`) only matters for a row that records an origin with `Evidence::inherited_from(config)`, which is what `generate` writes for a `yes` it carried over from the committed file. Such a row counts when its origin is not empty and every fact in it holds in the context's environment, or when `allow_inherited` is true (an empty origin names no facts, so it always needs `allow_inherited`); then `Resolved::inherited` (a `bool`) is true. A row that does not count resolves to `unverified (other environment)` with `inherited` false. A kept `no` row stays a plain `no` and is not inherited. A plain row probed in another environment stays `unverified (other environment)` whatever `allow_inherited` is. A provider ranks by, in order: satisfying the need first; then the preferred list in the order given (satisfying an earlier preferred capability beats satisfying more of the later ones); then its position in `preferred_providers`; then the order the providers were given. `Report::is_ok()` is false for a `reordered` file as well as for `missing`, `unexpected`, `stale`, a parse error and warnings; `carried` is the only list that never counts.

```rust
use capant::*;

let id = |s: &str| CapabilityId::new(s).unwrap();
let provider = |n: &str| Provider::new(n, vec![Surface::new(n, "1", Config::new())]).unwrap();
let linux = Config::new().with("os", "linux").unwrap();
let windows = Context::new(10, Config::new().with("os", "windows").unwrap());
let state = |m: &Matrix, allow: bool| {
    let r = resolve(m, &provider("m"), &id("k.a"), &windows, allow);
    (r.state.to_string(), r.inherited)
};
let row = |ev: Evidence| Row::capability(id("k.a"), "m", "1", State::Yes).evidence(ev);
// a plain row probed on linux: other environment, allowed or not
let plain = Matrix::from_rows(vec![row(Evidence::probe("p").environment(linux.clone()))]);
assert_eq!(state(&plain, false), ("unverified (other environment)".to_string(), false));
assert_eq!(state(&plain, true), ("unverified (other environment)".to_string(), false));
// a carried row: refused until allowed, then a flagged yes
let carried = Matrix::from_rows(vec![row(Evidence::probe("p").inherited_from(linux.clone()))]);
assert_eq!(state(&carried, false), ("unverified (other environment)".to_string(), false));
assert_eq!(state(&carried, true), ("yes".to_string(), true));

// a kept `no` row stays a plain `no`: only a kept `yes` is marked inherited
struct Away;
impl Prober for Away {
    fn can_probe(&self, _: &Provider) -> bool { false }
    fn probe(&self, _: &Provider, _: &CapabilityId, _: &Context) -> Outcome { unreachable!() }
}
let committed = Matrix::from_rows(vec![
    row(Evidence::probe("p").environment(linux.clone())),
    Row::capability(id("k.b"), "m", "1", State::No(Reason::Missing)),
]);
let kept = generate(&[provider("m")], &[id("k.a"), id("k.b")], &Away, &committed, &Context::new(10, linux.clone()));
let kept_b = resolve(&kept, &provider("m"), &id("k.b"), &Context::new(10, linux.clone()), false);
assert_eq!((kept_b.state.to_string(), kept_b.inherited), ("no (missing)".to_string(), false));
let kept_a = resolve(&kept, &provider("m"), &id("k.a"), &Context::new(10, linux.clone()), false);
assert_eq!((kept_a.state.to_string(), kept_a.inherited), ("yes".to_string(), true)); // control: the kept yes is inherited

// ranking: an earlier preferred capability beats two later ones; ties keep the order given
let cap = |n: &str| id(n);
let mut m = Matrix::new();
for (backend, caps) in [("a", vec!["k.x"]), ("b", vec!["k.y", "k.z"]), ("c", vec!["k.y", "k.z"])] {
    for c in caps {
        m.push(Row::capability(cap(c), backend, "1", State::Yes).evidence(Evidence::probe("p")));
    }
}
m.push(Row::capability(cap("k.base"), "a", "1", State::Yes).evidence(Evidence::probe("p")));
m.push(Row::capability(cap("k.base"), "b", "1", State::Yes).evidence(Evidence::probe("p")));
m.push(Row::capability(cap("k.base"), "c", "1", State::Yes).evidence(Evidence::probe("p")));
let need = Need::new(vec![cap("k.base")]).prefer(vec![cap("k.x"), cap("k.y"), cap("k.z")]);
let eval = evaluate(&[provider("c"), provider("b"), provider("a")], &need, &m, &Context::new(0, Config::new())).unwrap();
let order: Vec<&str> = eval.entries().iter().map(|e| e.provider.as_str()).collect();
assert_eq!(order, ["a", "c", "b"]); // a has the first preferred; c comes before b only because it was given first

// is_ok: a reordered file is not ok
let cs = [id("k.a"), id("k.b")];
struct Y;
impl Prober for Y {
    fn can_probe(&self, _: &Provider) -> bool { true }
    fn probe(&self, _: &Provider, _: &CapabilityId, _: &Context) -> Outcome { Outcome::Pass(Evidence::probe("p")) }
}
let ctx = Context::new(0, Config::new());
let fresh = generate(&[provider("m")], &cs, &Y, &Matrix::new(), &ctx);
let text = write(&fresh);
assert!(check(&text, &fresh, &ctx).is_ok()); // control
let mut lines: Vec<&str> = text.lines().collect();
lines.swap(1, 2);
let swapped = lines.join("\n") + "\n";
let report = check(&swapped, &fresh, &ctx);
assert!(report.reordered && !report.is_ok());
```

