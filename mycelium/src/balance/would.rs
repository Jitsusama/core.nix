//! What a follower's watch would do by the verdict it holds of the
//! pack ([`super::VerdictHeld`]): stop the machine named where it holds
//! no session, empty it where it holds some, or start one more. Said
//! in the lines a follower keeps and nothing more: nothing stops,
//! empties or starts a machine by a reading. It is the stopping and
//! starting of machines by demand run dry, so a day of kept lines
//! says what that would have done before anything does it.
//!
//! A stand-in until the change that says it: its cases are laid
//! first, and each is red on this.

use serde::{Deserialize, Serialize};

use super::Pack;

/// How long a watch holds one fewer of the same machine, unbroken,
/// before it says what it would do with it: twenty minutes.
pub const QUIET_SECONDS: i64 = 1200;

/// What a watch would do by the verdict it holds, as a kept line
/// says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Would {
    /// The act.
    pub act: Act,
    /// The machine it would stop or empty: none where it would start
    /// one, since a reading knows no machine that is stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// When the watch began to hold what it acts on, unbroken, as the
    /// line read then said its time.
    pub since: String,
}

impl Would {
    /// What a line says of it after what its watch holds, `named`
    /// drawing a machine's name as a line may print it.
    pub(super) fn said(&self, _named: impl Fn(&str) -> String) -> String {
        todo!("said by the change these cases are laid for")
    }
}

/// An act a watch would do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    /// Stop the machine: it holds no session.
    Stop,
    /// Empty the machine: it holds sessions, which would move first.
    Empty,
    /// Start one more machine.
    Start,
}

/// What a watch has held of the pack, line after line.
#[derive(Debug, Default)]
pub struct Unbroken {}

impl Unbroken {
    /// Takes in what a line's `pack` holds, the line read `at`,
    /// answering what the watch would do now.
    pub fn take(&mut self, _pack: Option<&Pack>, _at: &str) -> Option<Would> {
        todo!("judged by the change these cases are laid for")
    }
}

#[cfg(test)]
mod tests;
