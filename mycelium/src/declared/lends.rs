//! The share of its cores a machine lends to runs while it holds
//! sessions, as it declares it, read by itself, so a share this build
//! can't read spoils nothing else and is told to the log.

use serde::{Deserialize, Serialize};

/// The share of its cores a machine lends to runs while it holds
/// sessions, from none of them to all, by which placement ranks it for
/// a run that names cores. None where the machine declares no share,
/// and it then lends all.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Lends(Option<f64>);

// A share read is a number from none to one, so each equals itself.
impl Eq for Lends {}

impl Lends {
    /// Whether it says no share, so nothing is said of one.
    #[must_use]
    pub fn is_none(&self) -> bool {
        self.0.is_none()
    }

    /// How many of `cores` it lends while the machine holds sessions:
    /// the share of them, rounded down, and all where it says none.
    #[must_use]
    pub fn of(self, cores: u32) -> u32 {
        let Some(share) = self.0 else {
            return cores;
        };
        let most = f64::from(cores) * share;
        (0..=cores)
            .rev()
            .find(|lent| f64::from(*lent) <= most)
            .unwrap_or_default()
    }
}

/// Said in no shape but a number from none to one, as a later build
/// may write it, it says none, which spoils only the share, never the
/// rest of what's declared, and the log is told by the shape it came
/// in ([`super::rules_told::no_share`]). A share that says nothing
/// tells nothing; one written and past reading, as a number past any
/// counted is, reads as null and is told as one that says something.
impl<'de> Deserialize<'de> for Lends {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let (said, past) = crate::heard::word_or_past(said)?;
        let share = said.as_f64().filter(|share| (0.0..=1.0).contains(share));
        if share.is_none() && (past || !said.is_null()) {
            super::rules_told::no_share(&said);
        }
        Ok(Self(share))
    }
}
