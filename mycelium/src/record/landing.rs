//! What a session says it landed, as its record keeps it.

use serde::{Deserialize, Deserializer, Serialize, de};

/// The most letters kept of the line an approval went on: a longer one
/// is cut, since a record is passed to every node that hears the session.
const ON_MOST: usize = 200;

/// The most letters kept of the change a post is on, where its harness
/// cuts it.
const CHANGE_MOST: usize = 300;

/// The most letters kept of who wrote that change, where its harness
/// cuts it.
const AUTHOR_MOST: usize = 100;

/// The most letters one of a post's words holds. A word is kept as said,
/// known here or not, so a harness newer than this node loses no row;
/// a longer one is no word.
const WORD_MOST: usize = 64;

/// Something a session landed: a change merged, an item of its plan done,
/// an approving review it posted on another's change, or what else it
/// posted on one in its person's name.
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
    /// What makes it posts on a change and no merge, read and kept as
    /// an approval is, for the same reasons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub posted: Option<Box<Posted>>,
}

/// What a session posted on a change in its person's name, a review or
/// remarks, said as one landing a change so its person reads it among
/// what their sessions landed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Posted {
    /// What was posted, in its harness's word: `review` or `remark`.
    #[serde(deserialize_with = "word")]
    pub kind: String,
    /// The change posted on: its page, or its label where its host gives
    /// none. Never empty, and at most [`CHANGE_MOST`] letters.
    #[serde(deserialize_with = "change")]
    pub change: String,
    /// Who wrote the change, as its host names them, where it was read,
    /// at most [`AUTHOR_MOST`] letters.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "author"
    )]
    pub author: Option<String>,
    /// What a review said of the change as a whole, in its harness's
    /// word, where it said so: `comment`, `request-changes` or `approve`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "word_said"
    )]
    pub verdict: Option<String>,
    /// What lets the session post in its person's name, in its harness's
    /// word: `line`, a line of theirs in its log; `start`, its node
    /// saying they asked its start; `list`, the change being theirs or
    /// by an author they listed.
    #[serde(deserialize_with = "word")]
    pub on: String,
    /// How many posts the landing stands for.
    pub posts: u32,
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

/// The change an approval or a post names, refused where it names none.
fn named<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    let change = String::deserialize(said)?;
    if change.is_empty() {
        return Err(de::Error::custom("a landing on a change names the change"));
    }
    Ok(change)
}

/// The line an approval went on, cut where its [`ON_MOST`]th letter ends.
fn cut<'de, D: Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    let on = Option::<String>::deserialize(said)?;
    Ok(on.map(|on| on.chars().take(ON_MOST).collect()))
}

/// The change a post is on, refused where it names none and cut where
/// its [`CHANGE_MOST`]th letter ends.
fn change<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    let change = named(said)?;
    Ok(change.chars().take(CHANGE_MOST).collect())
}

/// Who wrote a change posted on, cut where its [`AUTHOR_MOST`]th letter
/// ends.
fn author<'de, D: Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    let author = Option::<String>::deserialize(said)?;
    Ok(author.map(|author| author.chars().take(AUTHOR_MOST).collect()))
}

/// One of a post's words, refused where it is empty or past
/// [`WORD_MOST`] letters.
fn word<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    bounded(String::deserialize(said)?)
}

/// A word a post may leave out, held to [`word`]'s bound where it is
/// said and none where it is said as null, as an author is.
fn word_said<'de, D: Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    Option::<String>::deserialize(said)?
        .map(bounded)
        .transpose()
}

/// `word`, where it is 1 to [`WORD_MOST`] letters.
fn bounded<E: de::Error>(word: String) -> Result<String, E> {
    if word.is_empty() || word.chars().count() > WORD_MOST {
        return Err(E::custom("a post's word is 1 to 64 letters"));
    }
    Ok(word)
}
