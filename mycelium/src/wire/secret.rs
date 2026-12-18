//! A secret's value on its way to the one command the person
//! approved for it, and the bounds it is held to.

use serde::{Deserialize, Serialize};

/// A secret's value on its way to the one command the person
/// approved for it ([`super::Request::Secret`]): the session that
/// asked, its want, the command and the variable the value goes in
/// as the machine that showed them to the person says them, how long
/// the command may run, and the value. Nothing of it is the asking
/// session's to say here: what runs is what the person saw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Secret {
    /// The session that asked for it.
    pub session: String,
    /// Its want's id, as its harness named it.
    pub want: String,
    /// The variable of the command's environment the value goes in.
    pub given: String,
    /// The command and its arguments.
    pub argv: Vec<String>,
    /// The most minutes the command may run.
    pub minutes: u32,
    /// The value.
    pub value: crate::hidden::Hidden,
    /// The machine that sends it, as the end of its link with this
    /// one says; absent where a client asks, which is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

impl Secret {
    /// The longest session one may name, in bytes; an id is 36.
    pub const SESSION_MOST: usize = 128;

    /// The longest want one may name, in bytes; a want's id is its
    /// kind and a time, some forty.
    pub const WANT_MOST: usize = 128;

    /// The longest name of a variable, in bytes.
    pub const GIVEN_MOST: usize = 128;

    /// The most bytes of a command, its words joined by spaces, as
    /// a run's are measured.
    pub const ARGV_MOST: usize = 8192;

    /// The most minutes a command may be given: the hour a secret
    /// ask is waited on at the most.
    pub const MINUTES_MOST: u32 = 60;

    /// The most bytes of a value: as much as an ask or its answer
    /// may hold.
    pub const VALUE_MOST: usize = 64 * 1024;

    /// What of this is past a bound or can't be what it says, in
    /// fixed words that say nothing of the value, or nothing where
    /// it is within them all: a session and a want that are named
    /// and no longer than their bounds; a variable's name of
    /// letters, digits and `_` that opens with no digit; a command
    /// of at least one word, the first not empty, no longer than
    /// its bound; minutes from one to the most; and a value of at
    /// least one byte and no more than its bound that holds no NUL,
    /// which no variable can. What it gives: what a link's end and
    /// a node keep and run of one is bounded and well formed,
    /// whoever sends it, and nothing is ever cut to fit.
    #[must_use]
    pub fn amiss(&self) -> Option<&'static str> {
        let named = |word: &str, most: usize| !word.is_empty() && word.len() <= most;
        let variable = |name: &str| {
            let mut letters = name.bytes();
            letters
                .next()
                .is_some_and(|first| first == b'_' || first.is_ascii_alphabetic())
                && letters.all(|letter| letter == b'_' || letter.is_ascii_alphanumeric())
        };
        let command = self.argv.iter().map(String::len).sum::<usize>() + self.argv.len();
        if !named(&self.session, Self::SESSION_MOST) || !named(&self.want, Self::WANT_MOST) {
            Some("it names no session or want, or one past 128 bytes")
        } else if !named(&self.given, Self::GIVEN_MOST) || !variable(&self.given) {
            Some("the variable it names is none a command's environment takes")
        } else if self.argv.first().is_none_or(String::is_empty) || command > Self::ARGV_MOST {
            Some("it names no command, or one past 8192 bytes")
        } else if self.minutes == 0 || self.minutes > Self::MINUTES_MOST {
            Some("its minutes are none from 1 to 60")
        } else if self.value.is_empty() || self.value.len() > Self::VALUE_MOST {
            Some("its value is empty or past 64 KiB")
        } else if self.value.reveal().contains(&0) {
            Some("its value holds a byte no variable can")
        } else {
            None
        }
    }
}
