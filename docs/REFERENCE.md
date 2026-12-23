# Reference: `Why`, `Outcome`, the stale-line order and the `Prober` bounds

Every row below is a compile-checked `assert_eq!` (the crate runs this page as a doctest), so a wrong cell fails the build. The README is the tutorial; this page is the look-up table a reader asked for.

## `Why`: what an `unverified (..)` says

| Variant | Prints as | When it occurs |
|---|---|---|
| `NoRow` | `no row` | `resolve` finds no row for this provider and capability |
| `NoEvidence` | `no evidence` | a `yes` row names no probe, or a probe returned `Pass` without naming itself |
| `Stale` | `stale` | a `yes` row is older than `Policy::max_age_secs`, or the tool version it recorded (`Evidence::tool_version`) differs from `Context::tool_versions[probe id]` (checked unless `Policy::require_tool_version_match` is `false`; a version recorded on one side only is not compared) |
| `OtherEnvironment` | `other environment` | a `yes` row was probed where the context's environment does not hold, and is not inherited |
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
| `can_probe` false, no whole committed rows | `unverified (not set up)` | every capability of that provider |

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
            _ => panic!("a probe bug"),
        }
    }
}

let id = |s: &str| CapabilityId::new(s).unwrap();
let surface = |n: &str| Provider::new(n, vec![Surface::new(n, "1", Config::new())]).unwrap();
let caps: Vec<_> = ["a.pass", "a.bare", "a.fail", "a.skip", "a.boom"].map(id).into();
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
```

## The order of `report.stale`

One line per stale committed `yes`, in the order the rows stand in the committed file: the order `generate` wrote them, which is the providers in the order given, then the capabilities in the order given.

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
```
