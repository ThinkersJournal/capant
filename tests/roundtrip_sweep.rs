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
        c = c.with(word(r, alpha), text(r, alpha, 5));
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
                assert!(!t.contains("!unwritable"), "a marked file was accepted\n{t:?}");
                assert_eq!(p.matrix.rows().len(), m.rows().len(), "a row was dropped\n{t:?}");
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
