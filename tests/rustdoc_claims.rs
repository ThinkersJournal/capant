// SPDX-License-Identifier: MIT OR Apache-2.0
//! Public items whose rustdoc states behaviour no other test names (ROADMAP C130): `Config::without`
//! ("This config without `key`") and `Provider::surfaces` / `generate` ("on the provider's primary
//! surface", "the first surface is the primary one").

use capant::*;

#[test]
fn without_drops_that_key_and_nothing_else() {
    let c = Config::parse("a=1;b=2;c=3").unwrap();
    assert_eq!(c.clone().without("b").to_string(), "a=1;c=3");
    // control: a key that is not there changes nothing
    assert_eq!(c.clone().without("zz"), c);
    // the other keys keep their values
    assert_eq!(c.without("a").get("c"), Some("3"));
}

struct AlwaysPass;

impl Prober for AlwaysPass {
    fn can_probe(&self, _: &Provider) -> bool {
        true
    }
    fn probe(&self, _: &Provider, _: &CapabilityId, _: &Context) -> Outcome {
        Outcome::Pass(Evidence::probe("p"))
    }
}

#[test]
fn surfaces_keep_their_order_and_generate_writes_rows_on_the_first_one() {
    let p = Provider::new(
        "db",
        vec![
            Surface::new("primary", "1", Config::new()),
            Surface::new("secondary", "2", Config::parse("os=linux").unwrap()),
        ],
    )
    .unwrap();
    assert_eq!(p.id(), "db");
    let names: Vec<&str> = p.surfaces().iter().map(|s| s.backend.as_str()).collect();
    assert_eq!(names, ["primary", "secondary"]);

    let cap = CapabilityId::new("kv.get").unwrap();
    let m = generate(
        &[p],
        &[cap],
        &AlwaysPass,
        &Matrix::new(),
        &Context::new(0, Config::new()),
    );
    assert_eq!(m.rows().len(), 1);
    assert_eq!(m.rows()[0].backend, "primary");
    // control: the second surface's backend is on no row
    assert!(m.rows().iter().all(|r| r.backend != "secondary"));
}

#[test]
fn reorder_satisfiers_is_stable_and_leaves_the_rejected_last() {
    // 130 providers: the first 120 satisfy, in three tie-break groups by index; the last 10 do not (the sort is a merge sort, so groups of this size would expose an unstable one)
    let table: Vec<Provider> = (0..130)
        .map(|i| {
            let n = format!("p{i:03}");
            Provider::new(n.clone(), vec![Surface::new(n, "1", Config::new())]).unwrap()
        })
        .collect();
    let cap = CapabilityId::new("kv.get").unwrap();
    let rows: Vec<Row> = (0..120)
        .map(|i| {
            Row::capability(cap.clone(), format!("p{i:03}"), "1", State::Yes)
                .evidence(Evidence::probe("p"))
        })
        .collect();
    let mut e = evaluate(
        &table,
        &Need::new(vec![cap]),
        &Matrix::from_rows(rows),
        &Context::new(0, Config::new()),
    )
    .unwrap();
    let group = |p: &str| p[1..].parse::<usize>().unwrap() % 3;
    e.reorder_satisfiers(|a, b| group(&a.provider).cmp(&group(&b.provider)));
    let names: Vec<&str> = e.entries().iter().map(|x| x.provider.as_str()).collect();
    // stable: within a group the original (index) order is kept
    for g in 0..3 {
        let members: Vec<&str> = names[..120]
            .iter()
            .copied()
            .filter(|n| group(n) == g)
            .collect();
        let mut sorted = members.clone();
        sorted.sort();
        assert_eq!(members, sorted, "group {g} lost its order");
    }
    // groups come out in comparator order, and the 10 rejected stay after, in their order
    let groups: Vec<usize> = names[..120].iter().map(|n| group(n)).collect();
    assert!(groups.windows(2).all(|w| w[0] <= w[1]), "{groups:?}");
    let rest: Vec<String> = (120..130).map(|i| format!("p{i:03}")).collect();
    assert_eq!(
        &names[120..],
        rest.iter().map(String::as_str).collect::<Vec<_>>()
    );
}

fn tool_version_state(recorded: Option<&str>, current: Option<&str>) -> State {
    let mut ev = Evidence::probe("p").at(100);
    if let Some(v) = recorded {
        ev = ev.tool_version(v);
    }
    let row = Row::capability(CapabilityId::new("cap").unwrap(), "a", "1", State::Yes).evidence(ev);
    let mut ctx = Context::new(100, Config::new());
    if let Some(v) = current {
        ctx.tool_versions.insert("p".into(), v.into());
    }
    let p = Provider::new("a", vec![Surface::new("a", "1", Config::new())]).unwrap();
    resolve(
        &Matrix::from_rows(vec![row]),
        &p,
        &CapabilityId::new("cap").unwrap(),
        &ctx,
        false,
    )
    .state
}

/// `Policy::require_tool_version_match`: "A version that is recorded on only one side cannot be
/// compared and is not stale." (ROADMAP C132)
#[test]
fn a_tool_version_recorded_on_one_side_only_is_not_stale() {
    // control: both sides recorded and equal is fine; both recorded and different is stale
    assert_eq!(tool_version_state(Some("1.0"), Some("1.0")), State::Yes);
    assert_ne!(tool_version_state(Some("1.0"), Some("2.0")), State::Yes);
    // only the context has a version: the row records none
    assert_eq!(tool_version_state(None, Some("2.0")), State::Yes);
    // only the row has a version: the context records none
    assert_eq!(tool_version_state(Some("1.0"), None), State::Yes);
}
