//! The models a sprout's asker says the person named, each with when
//! they typed it: what a sprout at either socket of a node says
//! under `persons_model`, and what its start's seed hands the
//! session it begins.

use serde::{Deserialize, Serialize};

/// The models the asker of a [`super::Sprout`] says the person
/// named (`persons_model`): on the wire a list of one to
/// [`Self::MOST`] of `{"model": NAME, "at": MILLISECONDS}`, a name
/// in small letters and when the person typed it, and left out
/// where it says none. It is a session's word alone, kept as what
/// that session says was typed is and of the same asker alone, and
/// it goes into the seed its start hands its session and nowhere
/// else: no node reads a name of it. Read whole or refused whole: a
/// list read in part would hand a session fewer models than the
/// person named with nothing said, so one of any other shape is no
/// sprout at all, and its refusal says the shape.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct PersonsModel(Vec<Named>);

/// One model the person named, and when they typed the line that
/// named it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Named {
    /// The model, by its id or the one word of it the person typed.
    model: String,
    /// When the person typed it, in milliseconds since the epoch.
    at: u64,
}

/// What refuses a `persons_model` of any other shape, at either
/// socket and of the command's own option.
const REFUSED: &str = "`persons_model` on a sprout takes a list of one to eight {\"model\": a \
                       model's name in small letters, \"at\": when the person typed it, in \
                       milliseconds}, so nothing was started: say it so, or leave it out";

impl PersonsModel {
    /// The key a sprout says them under, at either socket, and the
    /// key its start's seed hands them to its session under.
    pub const KEY: &str = "persons_model";

    /// The most models one sprout says.
    pub const MOST: usize = 8;

    /// The longest name a model is said by.
    pub const NAME_LONGEST: usize = 64;

    /// Whether it says none, so is left off the wire and out of a
    /// seed.
    #[must_use]
    pub fn unsaid(&self) -> bool {
        self.0.is_empty()
    }

    /// The list as a seed holds it, each model as it was said.
    #[must_use]
    pub fn seeded(&self) -> serde_json::Value {
        let said = |one: &Named| serde_json::json!({"model": one.model, "at": one.at});
        self.0.iter().map(said).collect()
    }

    /// The models `said` holds, where it is a list of one to
    /// [`Self::MOST`] and each of it is a name and a time and
    /// nothing beside.
    fn read(said: serde_json::Value) -> Option<Self> {
        let serde_json::Value::Array(said) = said else {
            return None;
        };
        if !(1..=Self::MOST).contains(&said.len()) {
            return None;
        }
        let named = |one| {
            let one = serde_json::from_value::<Named>(one).ok()?;
            is_a_name(&one.model).then_some(one)
        };
        said.into_iter().map(named).collect::<Option<_>>().map(Self)
    }
}

/// Whether `name` is one a model is said by: a small letter or a
/// digit, then small letters, digits, dots, underscores and dashes,
/// [`PersonsModel::NAME_LONGEST`] in all at the most, so it goes to
/// a program as one word and holds no sentence.
fn is_a_name(name: &str) -> bool {
    let small = |letter: u8| letter.is_ascii_lowercase() || letter.is_ascii_digit();
    let mut letters = name.bytes();
    name.len() <= PersonsModel::NAME_LONGEST
        && letters.next().is_some_and(small)
        && letters.all(|letter| small(letter) || matches!(letter, b'.' | b'_' | b'-'))
}

impl std::str::FromStr for PersonsModel {
    type Err = String;

    /// Reads the list as JSON says it, and refuses what is none, or
    /// a list of another shape, ending on what to say in its stead.
    fn from_str(said: &str) -> Result<Self, Self::Err> {
        let said = serde_json::from_str(said).ok();
        said.and_then(Self::read).ok_or_else(|| REFUSED.to_owned())
    }
}

impl<'de> Deserialize<'de> for PersonsModel {
    /// Reads the list whole, and refuses any other word by the
    /// shape the key takes, never by what the word holds.
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let said = crate::heard::word(said)?;
        Self::read(said).ok_or_else(|| serde::de::Error::custom(REFUSED))
    }
}
