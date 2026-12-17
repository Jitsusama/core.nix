//! What a person bids of a post in their name on a change, as a node
//! keeps it.

use jiff::Timestamp;
use serde::{Deserialize, Deserializer, Serialize, de};

use super::letters::spelled;

/// The most letters of the change a bidding is on. A longer one is no
/// bidding: it is half of the key, and one cut would stand for another
/// change that begins the same.
const CHANGE_MOST: usize = 300;

/// The most letters of the person who bids, the other half of the key,
/// refused past it as a change is.
const PERSON_MOST: usize = 100;

/// The most letters of a word a bidding says of how it was made. A word
/// is kept as said, known here or not, so a writer newer than this node
/// loses no bidding; a longer one is no word.
const WORD_MOST: usize = 64;

/// How many letters name a showing: the hex of a SHA-256 sum.
const SHOWING: usize = 64;

/// What a person bids of a post in their name on one change. It bears
/// no session: a review done for them is posted, held or dropped by
/// it on whichever machine holds the review, and after the session that
/// did it has gone.
///
/// One that can't be read whole is none, and so is one that says more
/// than this node reads, or a word a reader couldn't spell again: one
/// that holds a letter that doesn't show, or a blank at either end. A reader that took what it could would post
/// where the person bid a thing this node doesn't know, where a newer
/// writer narrowed the bidding, or by one no surface was proved for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bidding {
    /// The change bid on: its page, or its label where its host gives
    /// none. Never empty, and at most [`CHANGE_MOST`] letters.
    #[serde(deserialize_with = "change")]
    pub change: String,
    /// Who bids. Never empty, and at most [`PERSON_MOST`] letters.
    #[serde(deserialize_with = "person")]
    pub person: String,
    /// What they bid of a post there.
    pub mode: Mode,
    /// What made it, in its writer's word, such as `press` for a press
    /// of theirs.
    #[serde(deserialize_with = "by")]
    pub by: String,
    /// The surface of theirs it was made at, as the node that took it
    /// proved. A bidding that names none is none: the person's own
    /// login proves nothing, since each of their sessions runs under it.
    #[serde(deserialize_with = "surface")]
    pub surface: String,
    /// When they bid it.
    pub at: Timestamp,
    /// The showing it was pressed on, where its surface named one: the
    /// sum its harness made of what the row showed, in exactly
    /// [`SHOWING`] lowercase hex letters, kept whole and never read
    /// into. A review posts by it only the draft that was shown. One
    /// in any other shape is no bidding.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "showing"
    )]
    pub showing: Option<String>,
}

/// What a person bids of a post in their name on a change, in order
/// of how much each holds back, the least first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// It goes.
    Post,
    /// The review is done whole and held for one press of theirs.
    Show,
    /// Not this one. It is how an earlier bidding is taken back too.
    Decline,
}

/// What picking one answer of an ask bids of a post in the person's
/// name: the change and the mode of the bidding that pick makes, and
/// no more of one. Who bids, at which surface and when are what the
/// node that takes the pick proves, never what a session says.
///
/// It is read as a bidding is: whole or none, so one that says more
/// than this node reads, a mode it doesn't know or a change past a
/// bidding's bound is no offer of a bidding at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pick {
    /// The change a pick bids on, held as a bidding's is: never
    /// empty, and at most [`CHANGE_MOST`] letters.
    #[serde(deserialize_with = "change")]
    pub change: String,
    /// What a pick bids of a post there.
    pub mode: Mode,
    /// The showing a pick bids on, where the choice names one, held
    /// as a bidding's is.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "showing"
    )]
    pub showing: Option<String>,
}

impl Bidding {
    /// The change and the person it is kept by: a node holds one
    /// bidding of a person on a change.
    #[must_use]
    pub fn key(&self) -> (&str, &str) {
        (&self.change, &self.person)
    }

    /// Whether this one takes the place of `held`, a bidding by the same
    /// key: where it was bid later, and of two bid at the same instant,
    /// where it holds more back, a decline over a show over a post, or
    /// with the same mode says the greater `by`, then `surface`, by
    /// their bytes, then names a showing where the other names none, or
    /// the greater one. One that is neither writes over nothing, so
    /// whatever order biddings reach a node in, it ends holding the
    /// same one.
    #[must_use]
    pub fn replaces(&self, held: &Self) -> bool {
        let order = |bid: &Self| (bid.at, bid.mode);
        (order(self), &self.by, &self.surface, &self.showing)
            > (order(held), &held.by, &held.surface, &held.showing)
    }
}

/// The change a bidding is on, where it is 1 to [`CHANGE_MOST`] letters
/// a reader spells again ([`spelled`]).
fn change<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    spelled(String::deserialize(said)?, CHANGE_MOST, "change")
}

/// Who bids, where it is 1 to [`PERSON_MOST`] letters, spelled so.
fn person<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    spelled(String::deserialize(said)?, PERSON_MOST, "person")
}

/// How it was bid, where it is 1 to [`WORD_MOST`] letters, spelled so.
fn by<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    spelled(String::deserialize(said)?, WORD_MOST, "by")
}

/// The showing it was pressed on, where it is said and is exactly
/// [`SHOWING`] lowercase hex letters; refused, naming the field, where
/// it is any other text. One left out is read as none by the field's
/// default, and never comes here.
fn showing<'de, D: Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    let said = String::deserialize(said)?;
    let hex = |letter: u8| matches!(letter, b'0'..=b'9' | b'a'..=b'f');
    if said.len() != SHOWING || !said.bytes().all(hex) {
        return Err(de::Error::custom(format_args!(
            "`showing` is {SHOWING} lowercase hex letters"
        )));
    }
    Ok(Some(said))
}

/// The surface it was bid at, where it is 1 to [`WORD_MOST`] letters,
/// spelled so.
fn surface<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    spelled(String::deserialize(said)?, WORD_MOST, "surface")
}
