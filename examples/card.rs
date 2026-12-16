// SPDX-License-Identifier: MIT OR Apache-2.0
use capant::*;
fn main() {
    let id = CapabilityId::new("kv.get").unwrap();
    let mem = Provider::new("mem", vec![Surface::new("mem", "1", Config::new())]).unwrap();
    let row =
        Row::capability(id.clone(), "mem", "1", State::Yes).evidence(Evidence::probe("kv::get"));
    let matrix = Matrix::from_rows(vec![row]);
    let eval = evaluate(&[mem], &Need::new(vec![id]), &matrix, &Context::default()).unwrap();
    assert_eq!(eval.satisfying().next().unwrap().provider, "mem");
}
