// SPDX-License-Identifier: MIT OR Apache-2.0
//! Pick a backend from a matrix file and say why the others were not picked.
//!
//! ```text
//! cargo run --example select [matrix.tsv]
//! ```
//!
//! Without a path it reads the `matrix.tsv` beside this file. Exit 0: a backend qualifies.
//! Exit 1: none does. Exit 2: the file cannot be read or is refused.

use std::process::ExitCode;

use capant::*;

const BUILT_IN: &str = include_str!("matrix.tsv");

fn main() -> ExitCode {
    let text = match std::env::args().nth(1) {
        None => BUILT_IN.to_owned(),
        Some(path) => match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{path}: {e}");
                return ExitCode::from(2);
            }
        },
    };
    // A malformed line refuses the whole file: never carry on with the rows that did parse.
    let parsed = match parse(&text) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("matrix: {e}");
            return ExitCode::from(2);
        }
    };
    for w in &parsed.warnings {
        eprintln!("matrix: {w:?}");
    }

    let id = |s| CapabilityId::new(s).expect("a constant id");
    let table: Vec<Provider> = ["mem", "files", "sqlite"]
        .into_iter()
        .map(|n| Provider::new(n, vec![Surface::new(n, "1", Config::new())]).expect("one surface"))
        .collect();
    let need = Need::new(vec![id("kv.get"), id("kv.durable")]).prefer(vec![id("kv.fast_scan")]);
    // This file records no times or environments, so "now" and the environment do not matter here.
    let ctx = Context::new(0, Config::new());
    let eval = match evaluate(&table, &need, &parsed.matrix, &ctx) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };

    for entry in eval.entries() {
        let verdict = if entry.satisfies { "ok" } else { "no" };
        println!("{verdict} {}", entry.provider);
        for line in entry.explain() {
            println!("    {line}");
        }
    }
    match eval.satisfying_or_unmet() {
        Ok(ok) => {
            println!("use {}", ok[0].provider);
            ExitCode::SUCCESS
        }
        Err(unmet) => {
            eprintln!("{unmet}");
            ExitCode::from(1)
        }
    }
}
