//! What a session waits on its person for, as its presence says it, and
//! what its ask may be answered by.
//!
//! A presence is a stranger's words, so what a want says past its
//! kind, its start and its line is read leniently and held to bounds:
//! a word out of its shape or past its bound costs the want that word,
//! never the want, and never the session a want that fails to read
//! takes with it. An ask is the one word kept whole or not at all, so
//! no reader offers a person part of what a session asked.

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::bidding::Pick;

/// The most choices of an ask a record keeps. The harness holds a
/// look's choices to four and names no most for a question's, which
/// the ask tool's caller writes, so this bounds what a presence can
/// make a node hold well past any ask a person is put.
pub const CHOICES_MOST: usize = 16;

/// The most characters of a choice's value or its label, of the value
/// an ask recommends and of a want's id: what the harness holds a
/// look's choice to.
pub const NAME_MOST: usize = 200;

/// The most characters of a choice's description: what the harness
/// holds a look's to.
pub const DESCRIPTION_MOST: usize = 200;

/// The most a raising counts to: the largest whole number the harness,
/// which counts in JavaScript, holds without losing its last digits.
pub const RAISED_MOST: u64 = (1 << 53) - 1;

/// What a session waits on its person for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Want {
    /// Which want it is, as its session knows it and an answer names
    /// it: its kind and its start, `<kind>@<since>`, the same however
    /// its words change. A harness too old to say it leaves it out.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "name_or_none"
    )]
    pub id: Option<String>,
    /// What kind of wait, in the mesh's words: a question, an approval,
    /// blocked or an action.
    pub kind: String,
    /// Since when, as an RFC 3339 instant.
    pub since: String,
    /// What it asked or said, in one short line.
    pub said: String,
    /// The whole text it asked in, where it says more than `said`: its
    /// paragraphs and lines as written, for a reader that shows the
    /// question whole. A harness too old to say it leaves it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<String>,
    /// What it may be answered by, where it is an ask that says so.
    /// Boxed, as each record held pays for what it holds and few ask.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "ask_or_none"
    )]
    pub ask: Option<Box<Ask>>,
    /// That it is a call held while its person is away, which waits
    /// for them to be back, where an approval open at a screen asks
    /// them now. Written out only where it is.
    #[serde(
        default,
        skip_serializing_if = "std::ops::Not::not",
        deserialize_with = "said_true"
    )]
    pub held: bool,
    /// That it is a reply to a line of its person's that no window
    /// showed them, which asks only to be read, where a question waits
    /// on their answer. Written out only where it is.
    #[serde(
        default,
        skip_serializing_if = "std::ops::Not::not",
        deserialize_with = "said_true"
    )]
    pub answer: bool,
}

/// What an ask may be answered by, in the harness's own names, since a
/// record says a want as its session wrote it. The look an ask stands
/// for is no word of it: a look is read from the presence that says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ask {
    /// The answers it offers, in its order: [`CHOICES_MOST`] at most.
    pub choices: Vec<Choice>,
    /// The value it recommends, where it names one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommended: Option<String>,
    /// Whether an answer in the person's own words is taken, where it
    /// says.
    #[serde(rename = "allowOther", skip_serializing_if = "Option::is_none")]
    pub allow_other: Option<bool>,
    /// Which raising of its want it is, a count its session keeps from
    /// one to [`RAISED_MOST`]: an answer naming it is taken only while
    /// that raising is the one the want says. A harness from before
    /// the count says none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raised: Option<u64>,
}

impl Ask {
    /// The ask `said` is, or none where it is anything but an object
    /// whose `choices` is a list of at most [`CHOICES_MOST`], each a
    /// choice ([`Choice::said`]). So it is kept whole or not at all: a
    /// list cut short would read as all its session offered. What
    /// else it says is kept where it holds its shape, and left out
    /// alone where it doesn't.
    #[must_use]
    pub fn said(said: &Value) -> Option<Self> {
        let choices = said.get("choices")?.as_array()?;
        if choices.len() > CHOICES_MOST {
            return None;
        }
        let raised = said.get("raised").and_then(Value::as_u64);
        Some(Self {
            choices: choices.iter().map(Choice::said).collect::<Option<_>>()?,
            recommended: said.get("recommended").and_then(name).map(str::to_owned),
            allow_other: said.get("allowOther").and_then(Value::as_bool),
            raised: raised.filter(|count| (1..=RAISED_MOST).contains(count)),
        })
    }
}

/// One answer an ask offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Choice {
    /// What an answer that picks it gives its session.
    pub value: String,
    /// What it reads as, where it says: its first [`NAME_MOST`]
    /// characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// What follows from picking it, where it says: its first
    /// [`DESCRIPTION_MOST`] characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// What picking it bids of a post in the person's name, where it
    /// says: the node carries it to whichever machine's launcher shows
    /// the choice, and bids nothing by it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bid: Option<Pick>,
}

impl Choice {
    /// The choice `said` is, or none where it says no `value` in text
    /// of at most [`NAME_MOST`] characters: a value is what an answer
    /// gives back, so one cut would answer nothing. Its `label` and
    /// its `description` are only shown, so each is cut to its bound,
    /// and left out where it is no text. Its `bid` is kept whole or
    /// left out: one read in part would bid what its session never
    /// offered, and a choice without one still answers.
    fn said(said: &Value) -> Option<Self> {
        let shown = |word: &str, most: usize| {
            let said = said.get(word)?.as_str()?;
            Some(said.chars().take(most).collect())
        };
        Some(Self {
            value: said.get("value").and_then(name)?.to_owned(),
            label: shown("label", NAME_MOST),
            description: shown("description", DESCRIPTION_MOST),
            bid: said.get("bid").and_then(|bid| Pick::deserialize(bid).ok()),
        })
    }
}

/// `said` as a name: text of at most [`NAME_MOST`] characters, read no
/// further than one past the bound.
fn name(said: &Value) -> Option<&str> {
    said.as_str()
        .filter(|name| name.chars().nth(NAME_MOST).is_none())
}

/// A want's id as it was said, or none where it is no name.
fn name_or_none<'de, D: Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    let said = Value::deserialize(said)?;
    Ok(name(&said).map(str::to_owned))
}

/// A want's ask as it was said, or none where it is none
/// ([`Ask::said`]).
fn ask_or_none<'de, D: Deserializer<'de>>(said: D) -> Result<Option<Box<Ask>>, D::Error> {
    let said = Value::deserialize(said)?;
    Ok(Ask::said(&said).map(Box::new))
}

/// Whether a mark of a want was said as true, as the harness reads
/// one: anything else is no mark.
fn said_true<'de, D: Deserializer<'de>>(said: D) -> Result<bool, D::Error> {
    Ok(Value::deserialize(said)? == Value::Bool(true))
}
