//! The runs a machine takes for the machines beside it, as its node
//! counts them and as another machine's node reads them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The runs a machine takes for the machines beside it: what a worker
/// machine's door turned away and the machine beside it ran. A machine's
/// own word of itself, the names in it the machines that asked as its
/// links' ends said them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunsBeside {
    /// How many go on it now for each machine that asked, one with none
    /// left out.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub going: BTreeMap<String, u32>,
    /// How many it has taken since its node started, each counted as
    /// it began, so those refused are left out.
    #[serde(default)]
    pub ran: u64,
}

impl RunsBeside {
    /// The most machines that asked which another machine's word is
    /// kept for, more than a node of this build runs for at once.
    const MOST_MACHINES: usize = 16;

    /// The longest name another machine's word keeps such a machine by.
    const LONGEST_MACHINE: usize = 64;

    /// The word as another machine's node said it, bounded where it
    /// is read: a machine with none going, one not named as a machine
    /// is (letters, digits, `-`, `_` and `@`) and any past
    /// [`Self::MOST_MACHINES`] are left out, and a word that doesn't
    /// read as this build's is none, so that a newer node's word costs its
    /// record only this, never the whole machine.
    ///
    /// # Errors
    ///
    /// Fails only where the reader that hands the word does, as on
    /// text that is no JSON.
    pub fn heard<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Self>, D::Error> {
        let said = crate::heard::misread::word("beside", said)?;
        let Some(mut heard) = crate::heard::misread::mapped::<Self>("beside", said) else {
            return Ok(None);
        };
        let named = |machine: &str| {
            !machine.is_empty()
                && machine.len() <= Self::LONGEST_MACHINE
                && (machine.bytes())
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'@'))
        };
        (heard.going).retain(|machine, going| *going > 0 && named(machine));
        while heard.going.len() > Self::MOST_MACHINES {
            heard.going.pop_last();
        }
        Ok(Some(heard))
    }
}
