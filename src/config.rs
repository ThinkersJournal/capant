// SPDX-License-Identifier: MIT OR Apache-2.0
//! `k=v;k=v` fact maps (a surface's configuration, a row's environment).

use std::collections::BTreeMap;
use std::fmt;

/// Why a string is not a [`Config`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigError {
    /// A piece that is not `key=value` with a non-empty key.
    BadPair(String),
    /// A key or value given to [`Config::with`] that the `k=v;k=v` text could not read back:
    /// an empty key, a key holding `=`, or a key or value holding `;`, a tab or a line break.
    Unwritable(String),
    /// A key given twice.
    DuplicateKey(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::BadPair(p) => write!(f, "config piece {p:?} is not key=value"),
            ConfigError::Unwritable(p) => {
                write!(f, "config fact {p:?} cannot be written as key=value text")
            }
            ConfigError::DuplicateKey(k) => write!(f, "config key {k:?} appears twice"),
        }
    }
}

impl std::error::Error for ConfigError {}

/// An ordered map of facts. Displays sorted by key, so files diff stably.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Config(BTreeMap<String, String>);

impl Config {
    /// No facts.
    pub fn new() -> Self {
        Config::default()
    }

    /// Parse `k=v;k=v` (empty string is no facts).
    pub fn parse(s: &str) -> Result<Self, ConfigError> {
        let mut map = BTreeMap::new();
        if s.is_empty() {
            return Ok(Config(map));
        }
        for piece in s.split(';') {
            match piece.split_once('=') {
                Some((k, v)) if !k.is_empty() => {
                    if map.insert(k.to_owned(), v.to_owned()).is_some() {
                        return Err(ConfigError::DuplicateKey(k.to_owned()));
                    }
                }
                _ => return Err(ConfigError::BadPair(piece.to_owned())),
            }
        }
        Ok(Config(map))
    }

    /// This config plus one fact (replacing an existing value for the key), or
    /// [`ConfigError::Unwritable`] when [`Display`](fmt::Display) could write the fact and
    /// [`parse`](Config::parse) could not read it back: an empty key, a key holding `=`, or a key
    /// or value holding `;`, a tab or a line break. So every config built with `new` and `with`
    /// satisfies `Config::parse(&c.to_string()) == Ok(c)`.
    pub fn with(
        self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<Self, ConfigError> {
        let (key, value) = (key.into(), value.into());
        if Config::new()
            .with_unchecked(key.as_str(), value.as_str())
            .writable()
        {
            Ok(self.with_unchecked(key, value))
        } else {
            Err(ConfigError::Unwritable(format!("{key}={value}")))
        }
    }

    /// `with` without the check: for facts the crate has already read from a file or that the
    /// file writer will itself refuse.
    #[must_use]
    pub(crate) fn with_unchecked(
        mut self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.0.insert(key.into(), value.into());
        self
    }

    /// This config without `key`.
    #[must_use]
    pub fn without(mut self, key: &str) -> Self {
        self.0.remove(key);
        self
    }

    /// Whether every fact named here is also in `actual` with the same value. The empty config
    /// holds in everything.
    pub fn holds_in(&self, actual: &Config) -> bool {
        self.0.iter().all(|(k, v)| actual.0.get(k) == Some(v))
    }

    /// The value of a key.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }

    /// Whether the `k=v;k=v` text reads back as these same facts, inside one tab-separated cell.
    pub(crate) fn writable(&self) -> bool {
        let breaks = |c: char| matches!(c, ';' | '\t' | '\n' | '\r');
        self.0.iter().all(|(k, v)| {
            !k.is_empty() && !k.contains(|c| c == '=' || breaks(c)) && !v.contains(breaks)
        })
    }

    /// Every fact as `(key, value)`, in the order [`Display`](fmt::Display) writes them: sorted by
    /// key, each key once (`with` replaces a value and `parse` rejects a repeated key, so a
    /// config never holds two values for one key). An empty config yields nothing.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&str, &str)> + ExactSizeIterator {
        self.0.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// Whether there are no facts.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Display for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, (k, v)) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(";")?;
            }
            write!(f, "{k}={v}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_sorts() {
        let c = Config::parse("schema=none;collation=bin").unwrap();
        assert_eq!(c.to_string(), "collation=bin;schema=none");
        assert_eq!(Config::parse(&c.to_string()).unwrap(), c);
        assert_eq!(Config::parse("").unwrap(), Config::new());
    }

    #[test]
    fn iter_yields_pairs_sorted_by_key() {
        let c = Config::new()
            .with("mode", "fast")
            .unwrap()
            .with("arch", "x86_64")
            .unwrap()
            .with("os", "linux")
            .unwrap();
        let got: Vec<(&str, &str)> = c.iter().collect();
        assert_eq!(
            got,
            vec![("arch", "x86_64"), ("mode", "fast"), ("os", "linux")]
        );
    }

    #[test]
    fn iter_of_an_empty_config_yields_nothing() {
        assert_eq!(Config::new().iter().count(), 0);
        assert_eq!(Config::parse("").unwrap().iter().len(), 0);
    }

    #[test]
    fn iter_is_in_display_order() {
        let c = Config::parse("b=2;a=1;c=3").unwrap();
        let rebuilt = c
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(";");
        assert_eq!(rebuilt, c.to_string());
        assert_eq!(c.iter().next_back(), Some(("c", "3")));
        assert_eq!(c.iter().len(), 3);
    }

    #[test]
    fn a_key_is_yielded_once_with_its_latest_value() {
        let c = Config::new()
            .with("a", "1")
            .unwrap()
            .with("a", "2")
            .unwrap();
        assert_eq!(c.iter().collect::<Vec<_>>(), vec![("a", "2")]);
        assert_eq!(
            Config::parse("a=1;a=2"),
            Err(ConfigError::DuplicateKey("a".into()))
        );
    }

    #[test]
    fn an_equals_sign_in_a_value_round_trips_and_a_semicolon_is_refused() {
        let c = Config::new().with("url", "x=1&y=2").unwrap();
        assert_eq!(c.iter().collect::<Vec<_>>(), vec![("url", "x=1&y=2")]);
        assert_eq!(Config::parse(&c.to_string()).unwrap(), c);
        assert!(Config::new().with("list", "a;b").is_err());
    }

    #[test]
    fn with_never_builds_a_config_that_cannot_be_read_back() {
        let keys = ["", "a", "a=b", "a;b", "a\tb", "a\nb", "k"];
        let values = ["", "x", "x=1", "x;y", "x\ty", "x\ny", "x\ry", "=", ";"];
        let mut accepted = 0;
        for k in keys {
            for v in values {
                let base = Config::new().with("base", "1").unwrap();
                match base.with(k, v) {
                    Ok(c) => {
                        accepted += 1;
                        assert_eq!(Config::parse(&c.to_string()), Ok(c.clone()), "{k:?}={v:?}");
                    }
                    Err(_) => assert!(
                        k.is_empty()
                            || k.contains(['=', ';', '\t', '\n', '\r'])
                            || v.contains([';', '\t', '\n', '\r']),
                        "{k:?}={v:?} refused for no reason"
                    ),
                }
            }
        }
        assert!(
            accepted == 8,
            "control: ordinary facts are accepted ({accepted})"
        );
        assert_eq!(
            Config::new().with("a", "x;y"),
            Err(ConfigError::Unwritable("a=x;y".into()))
        );
        assert_eq!(
            Config::new().with("", "x"),
            Err(ConfigError::Unwritable("=x".into()))
        );
        assert_eq!(
            Config::new().with("u", "x=1").unwrap().get("u"),
            Some("x=1")
        );
    }

    #[test]
    fn an_unchecked_fact_is_still_not_writable() {
        let c = Config::new().with_unchecked("list", "a;b");
        assert!(!c.writable());
        assert_eq!(
            Config::parse(&c.to_string()),
            Err(ConfigError::BadPair("b".into()))
        );
    }

    #[test]
    fn rejects_malformed_pieces() {
        assert_eq!(Config::parse("a"), Err(ConfigError::BadPair("a".into())));
        assert_eq!(Config::parse("=v"), Err(ConfigError::BadPair("=v".into())));
        assert_eq!(
            Config::parse("a=1;a=2"),
            Err(ConfigError::DuplicateKey("a".into()))
        );
    }

    #[test]
    fn holds_in_is_a_subset_test_with_negative_controls() {
        let row = Config::parse("os=linux").unwrap();
        let actual = Config::parse("os=linux;arch=x86_64").unwrap();
        assert!(row.holds_in(&actual));
        assert!(Config::new().holds_in(&actual));
        assert!(
            !row.holds_in(&Config::parse("os=windows").unwrap()),
            "control: a different value must not match"
        );
        assert!(
            !row.holds_in(&Config::new()),
            "control: an absent fact must not match"
        );
    }
}
