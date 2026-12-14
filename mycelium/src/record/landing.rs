//! What a session says it landed, as its record keeps it.

use serde::{Deserialize, Deserializer, Serialize, de};

/// The most letters kept of the line an approval went on: a longer one
/// is cut, since a record is passed to every node that hears the session.
const ON_MOST: usize = 200;

/// Something a session landed: a change merged, an item of its plan done,
/// or an approving review it posted on another's change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Landing {
    /// When, as an RFC 3339 instant.
    pub at: String,
    /// What landed, by the name its own place gives it, such as
    /// `mycelium#81` or a plan's item.
    #[serde(rename = "ref")]
    pub reference: String,
    /// What it is, in one plain line.
    pub what: String,
    /// What it means to the person, when it means something to them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    /// What makes it an approval and no merge. A landing whose approval
    /// can't be read is none: read without it, it would stand as a change
    /// its session merged. Kept apart from the landing, since few
    /// landings are one and a node holds every session's landings read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval: Option<Box<Approval>>,
}

/// An approving review a session posted on another's change, said as a
/// landing so its person reads it among what their sessions landed and
/// can take it back from there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Approval {
    /// The change approved: its page, or its label where its host gives
    /// none. Never empty.
    #[serde(deserialize_with = "named")]
    pub change: String,
    /// Who wrote the change, as its host names them, where it was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// The review, by the id its host gave it, where it gave one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<String>,
    /// The person's newest line in the session as the review went, at
    /// most [`ON_MOST`] letters; none where only its node vouches for
    /// the session's start.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "cut"
    )]
    pub on: Option<String>,
    /// Once its session was asked to take it back: when, and how that
    /// went.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawn: Option<Withdrawn>,
}

/// How taking an approval back went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Withdrawn {
    /// When, as an RFC 3339 instant.
    pub at: String,
    /// How: `dismissed`, or why it wasn't, in words.
    pub how: String,
}

/// The change an approval names, refused where it names none.
fn named<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    let change = String::deserialize(said)?;
    if change.is_empty() {
        return Err(de::Error::custom("an approval names the change approved"));
    }
    Ok(change)
}

/// The line an approval went on, cut where its [`ON_MOST`]th letter ends.
fn cut<'de, D: Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    let on = Option::<String>::deserialize(said)?;
    Ok(on.map(|on| on.chars().take(ON_MOST).collect()))
}
