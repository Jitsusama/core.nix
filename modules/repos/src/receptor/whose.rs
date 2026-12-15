//! Whose asked review the GitHub receptor counts: the declared login's,
//! and that of each team the machine declares, as GitHub spells a team by
//! its organisation's login and its slug.

use receptor_say::Declared;

use crate::model::Change;

/// Whether a change asks a review the receptor counts.
pub trait Asks {
    /// Whether `change` asks a review counted here.
    fn asks(&self, change: &Change) -> bool;
}

impl Asks for Declared {
    /// Whether `change` asks this login's review, as GitHub matches
    /// logins, case aside.
    fn asks(&self, change: &Change) -> bool {
        change.review_asked_of.iter().any(|one| self.is(one))
    }
}

/// The teams a machine declares, each as `org/slug`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Teams(Vec<String>);

impl Teams {
    /// Whether `said`, as GitHub spells a team, is one declared, ASCII
    /// case aside, as GitHub matches organisations and slugs.
    fn holds(&self, said: &str) -> bool {
        self.0.iter().any(|team| team.eq_ignore_ascii_case(said))
    }
}

/// The declared login and teams, either of whose review a change may ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Whose {
    pub login: Declared,
    pub teams: Teams,
}

impl Asks for Whose {
    /// Whether `change` asks the login's review, or a declared team's.
    fn asks(&self, change: &Change) -> bool {
        self.login.asks(change)
            || (change.review_asked_through)
                .iter()
                .any(|team| self.teams.holds(team))
    }
}
