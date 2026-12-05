//! A unit, as mycelium names what a cell may sense: a source, then parts,
//! `changes/HOST/OWNER/NAME/NUMBER`. A unit is itself and all beneath it
//! by whole parts, compared byte for byte.

use std::collections::BTreeSet;

/// The most bytes a unit runs to.
const LONGEST: usize = 256;

/// The most letters a source runs to.
const LONGEST_SOURCE: usize = 16;

/// The most parts after the source.
const DEEPEST: usize = 8;

/// The most bytes a part runs to.
const LONGEST_PART: usize = 100;

/// One unit, held as it was said, so it goes back out byte for byte.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Unit(String);

impl Unit {
    /// The unit `said` names, read by mycelium's own grammar (its
    /// `src/sense/mod.rs`), or none: what mycelium wouldn't take as a
    /// unit is never handed to a program or back to it.
    pub fn parse(said: &str) -> Option<Self> {
        let (source, parts) = said.split_once('/')?;
        let sound = said.len() <= LONGEST
            && is_source(source)
            && parts.split('/').count() <= DEEPEST
            && parts.split('/').all(is_part);
        sound.then(|| Self(said.to_owned()))
    }

    /// The unit as it was said.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The source it is a unit of.
    pub fn source(&self) -> &str {
        self.0.split('/').next().unwrap_or_default()
    }

    /// The host it is of: its first part, which every unit has.
    pub fn host(&self) -> &str {
        self.0.split('/').nth(1).unwrap_or_default()
    }

    /// Whether `other` is this unit or one beneath it, by whole parts.
    pub fn holds(&self, other: &Self) -> bool {
        other
            .0
            .strip_prefix(&self.0)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

/// Whether `word` can name a source: 1 to 16 lowercase letters.
pub fn is_source(word: &str) -> bool {
    (1..=LONGEST_SOURCE).contains(&word.len()) && word.bytes().all(|each| each.is_ascii_lowercase())
}

/// Whether `part` can be a unit's part: 1 to 100 letters, digits, `.`,
/// `_` and `-`, not only dots and not opening with `-`.
fn is_part(part: &str) -> bool {
    (1..=LONGEST_PART).contains(&part.len())
        && part
            .bytes()
            .all(|each| each.is_ascii_alphanumeric() || matches!(each, b'.' | b'_' | b'-'))
        && !part.starts_with('-')
        && part.bytes().any(|each| each != b'.')
}

/// The cover of `units`: each once, and none beneath another, so nothing
/// is read twice where two realms want a repository and a change of it.
pub fn cover(units: impl IntoIterator<Item = Unit>) -> Vec<Unit> {
    let each: BTreeSet<Unit> = units.into_iter().collect();
    each.iter()
        .filter(|unit| !each.iter().any(|other| other != *unit && other.holds(unit)))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(said: &str) -> Unit {
        Unit::parse(said).unwrap_or_else(|| panic!("{said} is a unit"))
    }

    #[test]
    fn a_unit_is_read_by_mycelium_s_grammar() {
        let long = format!("changes/{}", vec!["a".repeat(84); 3].join("/"));
        for (said, taken) in [
            ("changes/git.example/jsama/tern/12", true),
            ("changes/git.example", true),
            ("changes/a/b/c/d/e/f/g/h", true),
            ("changes", false),
            ("changes/", false),
            ("changes/git.example/", false),
            ("changes/..", false),
            ("changes/-tern", false),
            ("Changes/git.example", false),
            ("chang3s/git.example", false),
            ("changes/git.example/js ama", false),
            ("changes/a/b/c/d/e/f/g/h/i", false),
            (long.as_str(), false),
        ] {
            assert_eq!(Unit::parse(said).is_some(), taken, "{said}");
        }
    }

    #[test]
    fn a_unit_s_host_is_its_first_part() {
        assert_eq!(unit("changes/git.example/jsama/tern").host(), "git.example");
        assert_eq!(unit("changes/git.example/jsama/tern").source(), "changes");
        assert_eq!(unit("changes/forge").host(), "forge");
    }

    #[test]
    fn a_unit_holds_itself_and_what_is_beneath_it_by_whole_parts() {
        let tern = unit("changes/git.example/jsama/tern");
        for (said, held) in [
            ("changes/git.example/jsama/tern", true),
            ("changes/git.example/jsama/tern/12", true),
            ("changes/git.example/jsama/ternary", false),
            ("changes/git.example/jsama/Tern", false),
            ("changes/git.example/jsama", false),
        ] {
            assert_eq!(tern.holds(&unit(said)), held, "{said}");
        }
    }

    #[test]
    fn a_cover_names_each_unit_once_and_none_beneath_another() {
        let covered = cover(
            [
                "changes/git.example/jsama/tern/12",
                "changes/git.example/jsama/tern",
                "changes/git.example/jsama/skiff/3",
                "changes/git.example/jsama/tern",
            ]
            .map(unit),
        );
        assert_eq!(
            covered,
            [
                "changes/git.example/jsama/skiff/3",
                "changes/git.example/jsama/tern"
            ]
            .map(unit)
        );
    }
}
