// SPDX-License-Identifier: MIT OR Apache-2.0
//! README: "The panic's own message still goes to standard error, as for any panic." Standard
//! error is where the default panic hook writes, so the test installs its own hook and checks
//! that `generate` leaves the hook in place and the panic reaches it. One test in this binary, so
//! no other test shares the process-wide hook.

use capant::*;
use std::sync::Mutex;

struct Boom;
impl Prober for Boom {
    fn can_probe(&self, _: &Provider) -> bool {
        true
    }
    fn probe(&self, _: &Provider, _: &CapabilityId, _: &Context) -> Outcome {
        panic!("boom from a probe")
    }
}

#[test]
fn a_probe_panic_still_reaches_the_panic_hook() {
    static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());
    std::panic::set_hook(Box::new(|info| {
        SEEN.lock().unwrap().push(info.to_string());
    }));
    let p = Provider::new("mem", vec![Surface::new("mem", "1", Config::new())]).unwrap();
    let m = generate(
        &[p],
        &[CapabilityId::new("kv.get").unwrap()],
        &Boom,
        &Matrix::new(),
        &Context::new(0, Config::new()),
    );
    let _ = std::panic::take_hook();
    assert_eq!(m.rows().len(), 1, "the run went on");
    let seen = SEEN.lock().unwrap();
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert!(seen[0].contains("boom from a probe"), "{seen:?}");
}
