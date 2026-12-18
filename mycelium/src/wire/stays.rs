//! Why the session a sprout starts stays on the machine it starts
//! on: what a sprout at either socket of a node says under `stays`,
//! and what its start's seed hands the session it begins.

use serde::{Deserialize, Serialize};

/// Why the session a [`super::Sprout`] starts stays on the machine
/// it starts on (`stays`), where its asker says so: on the wire one
/// line of 1 to [`Self::LONGEST`] characters that holds a letter
/// and no control character, a sentence of its asker's own, and
/// left out where it says none. A machine a person works at sends
/// the sessions nobody attends to machines made for them, and work
/// that only that machine serves must not go with them: whoever
/// starts such a session says why, here. It is its asker's word
/// alone, and it goes into the seed its start hands its session and
/// nowhere else: no node keeps it or reads a letter of it, and what
/// a session does with it is its harness's. Each run of whitespace
/// in it is read as one space and none opens or ends it, so it is
/// one line however it was said: its characters are counted after
/// that, and that line is what is held and written. A why read
/// where none was said would hold a session where nobody said it
/// stays, and one read as left out would let go a session that was
/// to stay, so one of any other shape is no sprout at all, and its
/// refusal says the shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct WhyItStays(String);

impl WhyItStays {
    /// The key a sprout says it under, at either socket, and the
    /// key its start's seed hands it to its session under.
    pub const KEY: &str = "stays";

    /// The most characters a why is said in, once its whitespace is
    /// read as single spaces.
    pub const LONGEST: usize = 240;

    /// Reads the why a sprout says under [`Self::KEY`], where it
    /// says the key at all: a key said is a why meant, so `null`
    /// under it is refused as any other value is, by what it is,
    /// and only a sprout without the key says none.
    ///
    /// # Errors
    ///
    /// When what is said is no line a why is said in.
    pub fn said<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Self>, D::Error> {
        Self::deserialize(said).map(Some)
    }

    /// The why, as one line.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What refuses a `stays` that is `other` than a line a why is said
/// in, at either socket and of the command's own option.
fn refused(other: &str) -> String {
    format!(
        "a sprout's `stays` is one line of 1 to {} characters saying why its session stays \
         where it starts, and this one is {other}: say why in a sentence, or leave the word out",
        WhyItStays::LONGEST
    )
}

impl std::str::FromStr for WhyItStays {
    type Err = String;

    /// Reads the line, each run of whitespace in it as one space
    /// and none at either end, and refuses one that is then empty,
    /// too long, without a letter or with a character that is no
    /// text, saying which and the shape that works.
    fn from_str(said: &str) -> Result<Self, Self::Err> {
        let line = said.split_whitespace().collect::<Vec<_>>().join(" ");
        let long = line.chars().count();
        let other = if line.is_empty() {
            "empty".to_owned()
        } else if long > Self::LONGEST {
            format!("{long} characters long")
        } else if line.chars().any(char::is_control) {
            "with a control character in it".to_owned()
        } else if !line.chars().any(char::is_alphabetic) {
            "without a letter in it".to_owned()
        } else {
            return Ok(Self(line));
        };
        Err(refused(&other))
    }
}

impl<'de> Deserialize<'de> for WhyItStays {
    /// Reads the one line and refuses anything else: a string by
    /// what is wrong with it, and any other value by what it is,
    /// `null` among them ([`Self::said`]).
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        match crate::heard::string_or_shape(said)? {
            Ok(said) => said.parse().map_err(serde::de::Error::custom),
            Err(other) => Err(serde::de::Error::custom(refused(other))),
        }
    }
}
