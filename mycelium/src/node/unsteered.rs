//! Why a steer the node read as one wasn't told, and whether it
//! was handed nowhere because the machine its session runs on is
//! out of reach: the node's own read of where the steer goes, or
//! the link's word that the steer went to none. Nothing of such a
//! steer was written anywhere, so whoever asked may keep it and
//! ask again as it stands, and the daemon interface answers it by
//! a code of its own ([`Refusal::Unreached`]). Every other steer
//! untold is as it was: one put to a link that went unanswered may
//! lie in its session's inbox already, and what the far machine's
//! node refuses crosses the link as words.

use std::fmt;

use crate::daemon::Refusal;
use crate::link::starts::Unsent;
use crate::record::{Session, State};

/// Why a steer wasn't told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Unsteered {
    /// Why, in the words it is refused by.
    pub(super) why: String,
    /// Whether it was handed nowhere because its session's machine
    /// is out of reach, so it may be told once asked again.
    unreached: bool,
}

impl Unsteered {
    /// A steer handed nowhere because its session's machine is out
    /// of reach, untold in the words `why`.
    pub(super) const fn handed_nowhere(why: String) -> Self {
        let unreached = true;
        Self { why, unreached }
    }

    /// Whether it was handed nowhere for reach, so whoever asked
    /// may keep it and ask again as it stands.
    pub(super) const fn went_nowhere(&self) -> bool {
        self.unreached
    }
}

/// Any refusal said in words alone says nothing of reach.
impl From<String> for Unsteered {
    fn from(why: String) -> Self {
        Self {
            why,
            unreached: false,
        }
    }
}

/// A steer its link answered nothing to was handed nowhere only
/// where it never went to the link ([`Unsent::sent`]).
impl From<Unsent> for Unsteered {
    fn from(unsent: Unsent) -> Self {
        Self {
            unreached: !unsent.sent,
            why: unsent.why,
        }
    }
}

impl From<Unsteered> for String {
    fn from(unsteered: Unsteered) -> Self {
        unsteered.why
    }
}

/// What the daemon interface answers it as, its words unchanged.
impl From<Unsteered> for Refusal {
    fn from(unsteered: Unsteered) -> Self {
        if unsteered.unreached {
            Self::Unreached(unsteered.why)
        } else {
            Self::Refused(unsteered.why)
        }
    }
}

impl fmt::Display for Unsteered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.why)
    }
}

/// The one machine a steer for `address` goes to, of those it runs on
/// (`running`, each once), `sessions` being every session going by it:
/// the only one; or `only`, where what is said was meant for that machine
/// alone and the address runs there, whoever else goes by it elsewhere.
///
/// # Errors
///
/// When it runs nowhere, on more machines than one with none named, or
/// not on the machine named, saying where it does. One that runs
/// nowhere while a session going by it stands on a machine out of
/// reach is untold as handed nowhere for that.
pub(super) fn steered_to(
    address: &str,
    running: &[String],
    only: Option<&str>,
    sessions: &[Session],
) -> Result<String, Unsteered> {
    match (only, running) {
        (Some(only), running) if running.iter().any(|one| one == only) => Ok(only.to_owned()),
        (Some(only), [_, ..]) => Err(Unsteered::from(format!(
            "{address} runs on {} now, not on {only}, where it asked from",
            running.join(" and ")
        ))),
        (_, [one]) => Ok(one.clone()),
        (_, []) => Err(sessions
            .iter()
            .find(|session| session.state == State::Unreachable)
            .map_or_else(
                || Unsteered::from(format!("no session goes by {address} now")),
                |session| Unsteered {
                    why: format!(
                        "{} is out of reach, so {address} can't be told now",
                        session.machine
                    ),
                    unreached: true,
                },
            )),
        (_, many) => Err(Unsteered::from(format!(
            "{address} runs on {}, so it isn't told twice",
            many.join(" and ")
        ))),
    }
}
