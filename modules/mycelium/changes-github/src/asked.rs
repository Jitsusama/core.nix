//! What a unit asks of GitHub: one change, or a repository's open ones.

use sense_reader::unit::Unit;

/// The host whose units are GitHub's.
pub const HOST: &str = "github.com";

/// The greatest number a change is asked by, which is GraphQL's greatest.
const GREATEST: u64 = 2_147_483_647;

/// A repository as GitHub names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    pub owner: String,
    pub name: String,
}

/// What one unit asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// Each change open in a repository.
    Open(Repository),
    /// One change, by its number.
    Change(Repository, u64),
}

impl Asked {
    /// What `unit` asks, or why it is refused unread.
    pub fn of(unit: &Unit) -> Result<Self, &'static str> {
        if unit.source() != "changes" || unit.host() != HOST {
            return Err("not a change of GitHub's");
        }
        let parts: Vec<&str> = unit.as_str().split('/').skip(2).collect();
        let repository = |owner: &str, name: &str| Repository {
            owner: owner.to_owned(),
            name: name.to_owned(),
        };
        match parts[..] {
            [] | [_] => Err("too many beneath it"),
            [owner, name] => Ok(Self::Open(repository(owner, name))),
            [owner, name, number] => numbered(number)
                .map(|number| Self::Change(repository(owner, name), number))
                .ok_or("not a change's number"),
            _ => Err("nothing is beneath a change"),
        }
    }
}

/// The number `said` writes as a change's own unit does: digits alone,
/// opening with no zero.
fn numbered(said: &str) -> Option<u64> {
    let digits = said.bytes().all(|each| each.is_ascii_digit());
    let number = said
        .parse()
        .ok()
        .filter(|_| digits && !said.starts_with('0'))?;
    (number <= GREATEST).then_some(number)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(said: &str) -> Result<Asked, &'static str> {
        Asked::of(&Unit::parse(said).unwrap_or_else(|| panic!("{said} is a unit")))
    }

    fn tern() -> Repository {
        Repository {
            owner: "jsama".to_owned(),
            name: "tern".to_owned(),
        }
    }

    #[test]
    fn a_unit_asks_a_change_or_the_open_changes_of_a_repository() {
        assert_eq!(
            asked("changes/github.com/jsama/tern"),
            Ok(Asked::Open(tern()))
        );
        assert_eq!(
            asked("changes/github.com/jsama/tern/12"),
            Ok(Asked::Change(tern(), 12))
        );
    }

    #[test]
    fn a_unit_github_can_t_answer_is_refused_with_why() {
        for (said, why) in [
            ("changes/github.com", "too many beneath it"),
            ("changes/github.com/jsama", "too many beneath it"),
            (
                "changes/git.example/jsama/tern/12",
                "not a change of GitHub's",
            ),
            ("mail/github.com/jsama/tern", "not a change of GitHub's"),
            (
                "changes/github.com/jsama/tern/twelve",
                "not a change's number",
            ),
            ("changes/github.com/jsama/tern/012", "not a change's number"),
            ("changes/github.com/jsama/tern/0", "not a change's number"),
            (
                "changes/github.com/jsama/tern/2147483648",
                "not a change's number",
            ),
            (
                "changes/github.com/jsama/tern/12/files",
                "nothing is beneath a change",
            ),
        ] {
            assert_eq!(asked(said), Err(why), "{said}");
        }
    }
}
