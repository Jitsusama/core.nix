//! What a session waits on its person for, as its presence says it, and
//! what its ask may be answered by.
//!
//! A presence is a stranger's words, so what a want says past its
//! kind, its start and its line is read leniently and held to bounds:
//! a word out of its shape or past its bound costs the want that word,
//! never the want, and never the session a want that fails to read
//! takes with it. An ask and a panel are the two words kept whole or
//! not at all, so no reader offers a person part of what a session
//! asked, or shows them part of what it drew as all of it.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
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

/// The most a panel's body holds, each line counting its characters
/// and one more for its end: what the harness holds a panel it says to
/// (`PANEL_BODY_CHARS`), which is what it holds a look's text to. A
/// want rides its session's presence, written anew at each change and
/// carried to every machine that reads the session, so this is what a
/// standing panel can add to each of those.
pub const PANEL_BODY_MOST: usize = 32_000;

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
    /// What its session would have drawn of it, where its harness
    /// draws nothing and so says it for the window that reads this
    /// record to draw. Boxed as an ask is, and fewer say one.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "panel_or_none"
    )]
    pub panel: Option<Box<Panel>>,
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
    /// That it is a rehearsal's: its session's harness marks it so,
    /// and a list of the person's leaves it out where its session's
    /// row says the session is a rehearsal too
    /// ([`super::left_out`]). Written out only where it is.
    #[serde(
        default,
        skip_serializing_if = "std::ops::Not::not",
        deserialize_with = "said_true"
    )]
    pub rehearsal: bool,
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

/// A panel as its want says it: what a session whose harness draws
/// nothing would have drawn past its want's line and its choices, in
/// the harness's own names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Panel {
    /// What it is headed by, where it says: one line of at most
    /// [`NAME_MOST`] characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Its content: each line as written and then its end, so that a
    /// body of many short lines is held as one text and not a text
    /// each, and its length in characters is what its bound counts.
    #[serde(serialize_with = "each_line")]
    body: String,
    /// How many lines its session left out past its bound, where it
    /// says: a count from one to [`RAISED_MOST`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut: Option<u64>,
}

impl Panel {
    /// The panel `said` is, or none where it is anything but an object
    /// whose `body` is a list of lines ([`line`]) that count to at most
    /// [`PANEL_BODY_MOST`]. So it is kept whole or not at all: a body
    /// cut short here would read as all its session drew, where the
    /// `cut` its session says is of its own cutting. Its `title` and
    /// its `cut` are only shown, so each is left out alone where it
    /// doesn't hold its shape.
    #[must_use]
    pub fn said(said: &Value) -> Option<Self> {
        let mut body = String::new();
        let mut counted = 0;
        for said in said.get("body")?.as_array()? {
            let line = line(said)?;
            counted += line.chars().count() + 1;
            if counted > PANEL_BODY_MOST {
                return None;
            }
            body.push_str(line);
            body.push('\n');
        }
        let title = said.get("title").filter(|title| line(title).is_some());
        let title = title.and_then(name).filter(|title| !title.is_empty());
        let cut = said.get("cut").and_then(Value::as_u64);
        Some(Self {
            title: title.map(str::to_owned),
            body,
            cut: cut.filter(|count| (1..=RAISED_MOST).contains(count)),
        })
    }
}

/// `said` as one line of a panel: text that holds no control character
/// but the tab, which a table is laid by. The harness says a line with
/// none, so one that holds a line's end or an escape is not a line as
/// written, and a reader that draws it would be turned by it.
fn line(said: &Value) -> Option<&str> {
    said.as_str()
        .filter(|line| !line.chars().any(|one| one.is_control() && one != '\t'))
}

/// A panel's body as the list of lines it was said as.
fn each_line<S: Serializer>(body: &str, to: S) -> Result<S::Ok, S::Error> {
    to.collect_seq(body.split_terminator('\n'))
}

/// `said` as a name: text of at most [`NAME_MOST`] characters, read no
/// further than one past the bound.
fn name(said: &Value) -> Option<&str> {
    said.as_str()
        .filter(|name| name.chars().nth(NAME_MOST).is_none())
}

/// A want's id as it was said, or none where it is no name.
fn name_or_none<'de, D: Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    let said = crate::heard::word(said)?;
    Ok(name(&said).map(str::to_owned))
}

/// A want's ask as it was said, or none where it is none
/// ([`Ask::said`]).
fn ask_or_none<'de, D: Deserializer<'de>>(said: D) -> Result<Option<Box<Ask>>, D::Error> {
    let said = crate::heard::word(said)?;
    Ok(Ask::said(&said).map(Box::new))
}

/// A want's panel as it was said, or none where it is none
/// ([`Panel::said`]): read by the one reader of a heard word, so a
/// panel that can't be read at all costs the want its panel and its
/// record nothing.
fn panel_or_none<'de, D: Deserializer<'de>>(said: D) -> Result<Option<Box<Panel>>, D::Error> {
    let said = crate::heard::word(said)?;
    Ok(Panel::said(&said).map(Box::new))
}

/// Whether a mark of a want was said as true, as the harness reads
/// one: anything else is no mark.
pub(super) fn said_true<'de, D: Deserializer<'de>>(said: D) -> Result<bool, D::Error> {
    Ok(crate::heard::word(said)? == Value::Bool(true))
}
