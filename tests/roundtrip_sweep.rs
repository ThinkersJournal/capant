// SPDX-License-Identifier: MIT OR Apache-2.0
//! A generated sweep of the writer and the parser (ROADMAP C2 follow-up). A fixed-seed generator
//! builds matrices whose text fields draw on awkward characters; each one must either write a file
//! that reads back to a matrix that writes the same bytes, or be marked `!unwritable` and refused.
//! The control: an alphabet with no awkward characters must read back equal to what went in.

use capant::*;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

const PLAIN: &[char] = &['a', 'b', 'z', '0', '9', '.', '-', '_', 'x'];
const AWKWARD: &[char] = &[
    'a', ';', '=', '\t', '\n', '\r', '#', ' ', '!', '"', '\\', 'é', '\u{a0}', '\u{2028}', ',',
];

fn text(r: &mut Rng, alpha: &[char], max: usize) -> String {
    let n = r.below(max + 1);
    (0..n).map(|_| alpha[r.below(alpha.len())]).collect()
}

fn word(r: &mut Rng, alpha: &[char]) -> String {
    let mut s = text(r, alpha, 6);
    if s.is_empty() {
        s.push('a');
    }
    s
}

fn config(r: &mut Rng, alpha: &[char]) -> Config {
    let mut c = Config::new();
    for _ in 0..r.below(3) {
        if let Ok(next) = c.clone().with(word(r, alpha), text(r, alpha, 5)) {
            c = next;
        }
    }
    c
}

fn state(r: &mut Rng, alpha: &[char]) -> State {
    match r.below(6) {
        0 => State::Yes,
        1 => State::No(Reason::Missing),
        2 => State::No(Reason::Wrong),
        3 => State::No(Reason::Other(word(r, alpha))),
        4 => State::Unverified(Why::Untested),
        _ => State::Unverified(Why::Other(word(r, alpha))),
    }
}

fn row(r: &mut Rng, alpha: &[char]) -> Row {
    let id = CapabilityId::new(format!("c{}", r.below(5))).unwrap();
    let mut row = Row::capability(id, word(r, alpha), word(r, alpha), state(r, alpha))
        .config(config(r, alpha));
    row.note = text(r, alpha, 8);
    row.metadata = config(r, alpha);
    if r.below(2) == 0 {
        row.evidence = Evidence::probe(word(r, alpha)).environment(config(r, alpha));
    }
    row
}

fn matrix(r: &mut Rng, alpha: &[char]) -> Matrix {
    Matrix::from_rows((0..1 + r.below(4)).map(|_| row(r, alpha)).collect())
}

#[test]
fn control_plain_text_reads_back_equal() {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    let mut checked = 0;
    for _ in 0..2000 {
        let m = matrix(&mut r, PLAIN);
        let t = write(&m);
        let p = parse(&t).unwrap_or_else(|e| panic!("plain matrix refused: {e}\n{t}"));
        assert_eq!(p.matrix.rows().len(), m.rows().len(), "no row dropped\n{t}");
        assert_eq!(write(&p.matrix), t, "canonical\n{t}");
        checked += 1;
    }
    assert_eq!(checked, 2000);
}

#[test]
fn awkward_text_is_faithful_or_marked_and_refused() {
    let mut r = Rng(0x2545_f491_4f6c_dd1d);
    let (mut read_back, mut refused) = (0, 0);
    for _ in 0..4000 {
        let m = matrix(&mut r, AWKWARD);
        let t = write(&m);
        match parse(&t) {
            Ok(p) => {
                assert!(
                    !t.contains("!unwritable"),
                    "a marked file was accepted\n{t:?}"
                );
                assert_eq!(
                    p.matrix.rows().len(),
                    m.rows().len(),
                    "a row was dropped\n{t:?}"
                );
                assert_eq!(write(&p.matrix), t, "write(parse(write(m))) differs\n{t:?}");
                read_back += 1;
            }
            Err(_) => {
                assert!(t.contains("!unwritable"), "refused without the mark\n{t:?}");
                refused += 1;
            }
        }
    }
    // Both arms must be exercised, or the sweep proves nothing about the other.
    assert!(read_back > 100, "only {read_back} matrices read back");
    assert!(refused > 100, "only {refused} matrices refused");
}

/// The two rows printed in the README's hand-written-file paragraph.
#[test]
fn the_readmes_hand_written_rows_parse_as_it_says() {
    let header =
        "subject_kind\tsubject\tbackend\tversion\tconfig\tenabled\treason\tmetadata\tnote\n";
    let text = format!(
        "{header}capability\tkv.get\tmem\t1\t\tyes\t\tprobe=kv::get\t\ncapability\tkv.get\tfs\t1\t\tno\tmissing\t\t\n"
    );
    let p = parse(&text).unwrap();
    assert_eq!(p.matrix.rows().len(), 2);
    assert_eq!(
        p.matrix.rows()[0].evidence.probe.as_deref(),
        Some("kv::get")
    );
    assert_eq!(p.matrix.rows()[1].state, State::No(Reason::Missing));
    // Control: the same `yes` row without `probe=` has no probe in its evidence.
    let bare = format!("{header}capability\tkv.get\tmem\t1\t\tyes\t\t\t\n");
    let q = parse(&bare).unwrap();
    assert_eq!(q.matrix.rows()[0].evidence.probe, None);
}

#[test]
fn a_config_built_with_the_checked_with_always_reads_back() {
    // For any config built through `with`, `parse(display(c)) == c`; a refused fact is skipped
    // (the refusal is the other half of the guarantee). The control counts both outcomes, so a
    // generator that only ever produced refusals, or only accepted facts, fails.
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    let (mut accepted, mut refused) = (0, 0);
    for round in 0..3000 {
        let alpha = if round % 2 == 0 { PLAIN } else { AWKWARD };
        let mut c = Config::new();
        for _ in 0..r.below(6) {
            let (k, v) = (text(&mut r, alpha, 6), text(&mut r, alpha, 6));
            match c.clone().with(k.clone(), v.clone()) {
                Ok(next) => {
                    accepted += 1;
                    c = next;
                    assert_eq!(Config::parse(&c.to_string()), Ok(c.clone()), "{k:?}={v:?}");
                    assert_eq!(
                        c.iter().count(),
                        c.to_string().split(';').filter(|s| !s.is_empty()).count()
                    );
                }
                Err(_) => {
                    refused += 1;
                    assert!(
                        k.is_empty()
                            || k.contains(['=', ';', '\t', '\n', '\r'])
                            || v.contains([';', '\t', '\n', '\r']),
                        "{k:?}={v:?} refused for no reason"
                    );
                }
            }
        }
    }
    assert!(
        accepted > 1000 && refused > 1000,
        "control: accepted {accepted}, refused {refused}"
    );
}
