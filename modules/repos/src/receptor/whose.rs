//! Whose asked review the GitHub receptor counts: the declared login's,
//! and that of each team the machine declares, as GitHub spells a team by
//! its organisation's login and its slug.

use std::ffi::OsString;

use receptor_say::Declared;

use crate::model::Change;

/// Whether a change asks a review the receptor counts, and how.
pub trait Asks {
    /// Whether `change` asks a review counted here.
    fn asks(&self, change: &Change) -> bool {
        self.way(change).is_some()
    }

    /// How `change` asks a review counted here, as mycelium takes a way:
    /// `directly` where it asks the login, else `through:ORG/SLUG` of the
    /// first declared team it asks, as GitHub spells that team; none
    /// where it asks no review counted here.
    fn way(&self, change: &Change) -> Option<String>;
}

impl Asks for Declared {
    /// `directly` where `change` asks this login's review, as GitHub
    /// matches logins, case aside.
    fn way(&self, change: &Change) -> Option<String> {
        (change.review_asked_of.iter().any(|one| self.is(one))).then(|| "directly".to_owned())
    }
}

/// The teams a machine declares, each as `org/slug`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Teams(Vec<String>);

impl Teams {
    /// The teams `declared` names, separated by commas: each word naming
    /// an organisation's login and a slug whole, and no other.
    pub fn of(declared: Option<OsString>) -> Self {
        // A value that isn't unicode names no team GitHub could spell, so
        // it declares none, as an unset one does.
        let declared = declared.and_then(|said| said.into_string().ok());
        Self(
            declared
                .iter()
                .flat_map(|said| said.split(','))
                .filter(|word| is_team(word))
                .map(str::to_owned)
                .collect(),
        )
    }

    /// Whether `said`, as GitHub spells a team, is one declared, ASCII
    /// case aside, as GitHub matches organisations and slugs.
    fn holds(&self, said: &str) -> bool {
        self.0.iter().any(|team| team.eq_ignore_ascii_case(said))
    }
}

/// Whether `word` names a team whole: an organisation's login, as GitHub
/// letters one, then `/` and a slug of letters, digits, `-`, `_` and `.`.
fn is_team(word: &str) -> bool {
    word.split_once('/').is_some_and(|(organisation, slug)| {
        Declared::login(Some(organisation.into())).is_some()
            && !slug.is_empty()
            && slug
                .bytes()
                .all(|letter| letter.is_ascii_alphanumeric() || b"-_.".contains(&letter))
    })
}

/// The declared login and teams, either of whose review a change may ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Whose {
    pub login: Declared,
    pub teams: Teams,
}

impl Asks for Whose {
    /// `directly` where `change` asks the login's review, else through
    /// the first declared team's it asks.
    fn way(&self, change: &Change) -> Option<String> {
        self.login.way(change).or_else(|| {
            (change.review_asked_through)
                .iter()
                .find(|team| self.teams.holds(team))
                .map(|team| format!("through:{team}"))
        })
    }
}
