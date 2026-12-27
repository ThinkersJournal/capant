// SPDX-License-Identifier: MIT OR Apache-2.0
//! CapAnt: a capability engine. Developers declare NEEDS in order of importance, providers have
//! recorded capabilities with evidence, and CapAnt returns every provider ranked, each with why.
//!
//! A capability is [`State::Yes`] only with recorded evidence; no row, a `yes` without a probe, a
//! stale row, or a row from another environment is [`State::Unverified`], never `Yes`. There is no
//! closest match: only providers whose required capabilities are all `Yes` may be opened from an
//! [`Evaluation`]. See `docs/DESIGN.md`.
//!
//! ```
//! use capant::*;
//! let id = |s: &str| CapabilityId::new(s).unwrap();
//! let provider = |name: &str| {
//!     Provider::new(name, vec![Surface::new(name, "1", Config::new())]).unwrap()
//! };
//! let mut matrix = Matrix::new();
//! matrix.push(
//!     Row::capability(id("kv.get"), "mem", "1", State::Yes).evidence(Evidence::probe("kv::get")),
//! );
//! let table = [provider("mem"), provider("fs")];
//! let ctx = Context::new(0, Config::new());
//! let eval = evaluate(&table, &Need::new(vec![id("kv.get")]), &matrix, &ctx).unwrap();
//! assert_eq!(eval.satisfying().map(|e| e.provider.as_str()).collect::<Vec<_>>(), ["mem"]);
//! assert!(eval.check("fs").is_err()); // `fs` has no row: unverified, not "probably yes"
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(doctest)]
#[doc = include_str!("../docs/REFERENCE.md")]
struct ReferenceDoctests;

/// README: `Warning` implements `Display`. The first block must compile because of that; the
/// second, the same bound on a type without `Display` (`Row`), must fail (the control).
///
/// ```
/// fn needs_display<T: std::fmt::Display>() {}
/// needs_display::<capant::Warning>();
/// ```
///
/// ```compile_fail
/// fn needs_display<T: std::fmt::Display>() {}
/// needs_display::<capant::Row>();
/// ```
#[cfg(doctest)]
struct WarningHasNoDisplay;

/// README: `Resolved` is `#[non_exhaustive]`. A struct literal outside the crate must fail to
/// compile because of that; the control builds the same four field values and compiles.
///
/// ```compile_fail
/// use capant::*;
/// let _ = Resolved { state: State::Yes, inherited: false, evidence: None, elsewhere: Vec::new() };
/// ```
///
/// ```
/// use capant::*;
/// let _: (State, bool, Option<Evidence>, Vec<Surface>) = (State::Yes, false, None, Vec::new());
/// ```
#[cfg(doctest)]
struct ResolvedIsNonExhaustive;

/// README: `Why` is `#[non_exhaustive]`. A `match` naming all eight variants and no wildcard must
/// fail to compile outside the crate because of that; the control adds the wildcard and compiles.
///
/// ```compile_fail
/// use capant::*;
/// fn f(w: Why) -> u8 {
///     match w {
///         Why::NoRow => 0,
///         Why::NoEvidence => 1,
///         Why::Stale => 2,
///         Why::OtherEnvironment => 3,
///         Why::NoControl => 4,
///         Why::NotSetUp => 5,
///         Why::Untested => 6,
///         Why::Other(_) => 7,
///     }
/// }
/// ```
///
/// ```
/// use capant::*;
/// fn f(w: Why) -> u8 {
///     match w {
///         Why::NoRow => 0,
///         Why::NoEvidence => 1,
///         Why::Stale => 2,
///         Why::OtherEnvironment => 3,
///         Why::NoControl => 4,
///         Why::NotSetUp => 5,
///         Why::Untested => 6,
///         Why::Other(_) => 7,
///         _ => 8,
///     }
/// }
/// ```
#[cfg(doctest)]
struct WhyIsNonExhaustive;

mod config;
mod engine;
#[cfg(test)]
mod error_table;
mod file;
mod generate;
mod id;
mod matrix;
mod state;
pub mod time;

pub use config::{Config, ConfigError};
pub use engine::{
    CheckError, Choice, Context, DuplicateProvider, Entry, Evaluation, Need, NeedOutcome,
    NoSurface, Policy, Provider, ProviderUnmet, Resolved, Role, Surface, Unmet, evaluate, resolve,
};
pub use file::{ParseError, Parsed, Warning, parse, write};
pub use generate::{Outcome, Prober, Report, check, generate};
pub use id::{CapabilityId, IdError};
pub use matrix::{Matrix, Row};
pub use state::{Evidence, Reason, State, Timestamp, Why};
