//! What a session's own machine's node says of its return after a
//! boot, read so that a word this build can't read costs that word
//! and no other.

use serde::{Deserialize, Serialize};

use crate::record::Returning;

/// What a session's own machine's node says of it for a link to
/// carry beside its presence ([`crate::wire::Request::Returns`]): the
/// words of its row that only that node can say. Any in a
/// shape this build can't read, as a later node may say it, is read
/// as none said: it costs that word and no other, of its session or
/// of another the answer names. So is all a node says of a session, where that is
/// no map of words. What was so read is noted by its key (`unread`)
/// for the asker to say, never by what it said.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Returned {
    /// The holds it stood in before the one it stands in now, newest
    /// first, as its row says them
    /// ([`crate::record::Session::held_before`]).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub held_before: Vec<String>,
    /// How its return after a boot stands, as its row says it
    /// ([`crate::record::Session::returning`]), without the node's
    /// own sentence (`said`): that is for a hand on its machine, and
    /// crosses no link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returning: Option<Returning>,
    /// Whether it is a rehearsal, as its row says it
    /// ([`crate::record::Session::rehearsal`]): said only as `true`,
    /// and left out of a session that is none.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub rehearsal: bool,
    /// What of it this build couldn't read, where it read an answer:
    /// a reader's own note, which no node says and nothing sends.
    #[serde(skip)]
    pub unread: Vec<Unread>,
}

/// A word of what a node says of a session's return that this build
/// couldn't read ([`Returned::unread`]), named as a line says it: by
/// the key it was said under, and never by what it said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    /// All it said of the session, which was no map of words.
    Entry,
    /// The holds it stood in before, or one among them.
    HeldBefore,
    /// How its return stands.
    Returning,
    /// Whether it is a rehearsal.
    Rehearsal,
}

impl std::fmt::Display for Unread {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Entry => "every word",
            Self::HeldBefore => "`held_before`",
            Self::Returning => "`returning`",
            Self::Rehearsal => "`rehearsal`",
        })
    }
}

impl<'de> Deserialize<'de> for Returned {
    /// Reads what a node says of a session so that a shape this build
    /// can't read costs its word and not the answer ([`Self::read`]).
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Ok(Self::read(crate::heard::word(from)?))
    }
}

impl Returned {
    /// The most sessions one ask names.
    pub const MOST: usize = 1024;

    /// What `said`, a node's word of one session, holds that this
    /// build reads. A word left out or said as null is none said.
    /// Holds that are no list are none, and anything among them but
    /// a string is left out; a return that doesn't read is none; a
    /// rehearsal is said by `true` alone, `false` saying none, and
    /// any other shape is none; and anything but a map of words,
    /// null among it, says none of them. Each of those is noted by
    /// its key.
    fn read(said: serde_json::Value) -> Self {
        use serde_json::Value;
        let Value::Object(mut words) = said else {
            return Self {
                unread: vec![Unread::Entry],
                ..Self::default()
            };
        };
        let mut unread = Vec::new();
        let held_before = match words.remove("held_before") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(ids)) => {
                let read: Vec<String> = (ids.iter().filter_map(Value::as_str))
                    .map(str::to_owned)
                    .collect();
                if read.len() < ids.len() {
                    unread.push(Unread::HeldBefore);
                }
                read
            }
            Some(_) => {
                unread.push(Unread::HeldBefore);
                Vec::new()
            }
        };
        let returning = match words.remove("returning") {
            None | Some(Value::Null) => None,
            Some(said) => {
                let read = serde_json::from_value(said).ok();
                if read.is_none() {
                    unread.push(Unread::Returning);
                }
                read
            }
        };
        let rehearsal = match words.remove(crate::record::REHEARSAL) {
            None | Some(Value::Null) => false,
            Some(Value::Bool(said)) => said,
            Some(_) => {
                unread.push(Unread::Rehearsal);
                false
            }
        };
        Self {
            held_before,
            returning,
            rehearsal,
            unread,
        }
    }
}
