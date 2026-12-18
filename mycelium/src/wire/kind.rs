//! The kind of work a sprout hands over: what a sprout at either
//! socket of a node says under `kind`, and what its start's seed
//! hands the session it begins.

use serde::{Deserialize, Serialize};

/// The kind of work a [`super::Sprout`] hands over (`kind`), where
/// its asker says one: on the wire one word, a small letter and
/// then small letters, digits and dashes, [`Self::LONGEST`] in all
/// at the most, such as `build`, and left out where it says none.
/// It is no hypha's kind and no document's. It is its asker's word
/// alone, and it goes into the seed its start hands its session and
/// nowhere else: no node lists kinds, counts them, keeps one or
/// judges by one, and what a session does with the word is its
/// harness's. A word read as another would hand a session a kind
/// nobody said, so one of any other shape is no sprout at all, and
/// its refusal says the shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct KindOfWork(String);

impl KindOfWork {
    /// The key a sprout says it under, at either socket, and the
    /// key its start's seed hands it to its session under.
    pub const KEY: &str = "kind";

    /// The longest word a kind is said by.
    pub const LONGEST: usize = 32;

    /// Whether `word` is one a kind is said by: a small letter,
    /// then small letters, digits and dashes, [`Self::LONGEST`] in
    /// all at the most, so it goes into a seed as one word and holds
    /// no sentence.
    #[must_use]
    pub fn is_one(word: &str) -> bool {
        let mut letters = word.bytes();
        word.len() <= Self::LONGEST
            && letters
                .next()
                .is_some_and(|first| first.is_ascii_lowercase())
            && letters.all(|letter| {
                letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == b'-'
            })
    }

    /// Reads the kind a sprout says under [`Self::KEY`], where it
    /// says the key at all: a key said is a word meant, so `null`
    /// under it is refused as any other value is, by what it is,
    /// and only a sprout without the key says none.
    ///
    /// # Errors
    ///
    /// When what is said is no word a kind is said by.
    pub fn said<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Self>, D::Error> {
        Self::deserialize(said).map(Some)
    }

    /// The word, as it was said.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The most a refusal says back of a word that is no kind, in
/// characters as it is said back, its quotes among them: an asker
/// may say megabytes, and the refusal is one line, answered whole.
const SHOWN_MOST: usize = 40;

/// The first letters of `word` as a refusal says them back: in
/// quotes, as a string is written, with each backtick as its code
/// point, since a backtick in a refusal marks a call to run; and as
/// many of them as are said in [`SHOWN_MOST`] characters or fewer.
fn shown(word: &str) -> String {
    let said_back = |part: &str| format!("{part:?}").replace('`', "\\u{60}");
    let mut shown = String::new();
    for letter in word.chars() {
        shown.push(letter);
        if said_back(&shown).chars().count() > SHOWN_MOST {
            shown.pop();
            break;
        }
    }
    said_back(&shown)
}

/// What refuses a `kind` that is `other` than a word a kind is said
/// by, at either socket and of the command's own option.
fn refused(other: &str) -> String {
    format!(
        "a sprout's kind is 1 to {} of a-z, 0-9 and -, a letter first, which {other} isn't; \
         say one that is",
        KindOfWork::LONGEST
    )
}

impl std::str::FromStr for KindOfWork {
    type Err = String;

    /// Reads the one word, letter for letter, and refuses any other
    /// saying it back and the shape that works.
    fn from_str(said: &str) -> Result<Self, Self::Err> {
        if Self::is_one(said) {
            Ok(Self(said.to_owned()))
        } else {
            Err(refused(&shown(said)))
        }
    }
}

impl<'de> Deserialize<'de> for KindOfWork {
    /// Reads the one word and refuses anything else: a string by
    /// what it holds, said back in part, and any other value by
    /// what it is, `null` among them ([`Self::said`]).
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let other = match crate::heard::word(said)? {
            serde_json::Value::String(said) => {
                return said.parse().map_err(serde::de::Error::custom);
            }
            serde_json::Value::Null => "null",
            serde_json::Value::Bool(_) => "a boolean",
            serde_json::Value::Number(_) => "a number",
            serde_json::Value::Array(_) => "a list",
            serde_json::Value::Object(_) => "an object",
        };
        Err(serde::de::Error::custom(refused(other)))
    }
}
