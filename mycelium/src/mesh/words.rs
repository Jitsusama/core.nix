//! The words of a presence a session is made of, named once.
//!
//! A session writes its presence many times a minute, and most of
//! what it writes there is for whoever draws it: nothing here makes
//! a session of it. What does is read in two ways. The words
//! [`super::session`] reads through `Said` are that struct's
//! fields, and the rest are read by hand, so that a part that can't
//! be read costs only itself: its mission, the process and the wake
//! file that say which hold is its own ([`super::held_by`]), and
//! what a link writes into the presence of a session on another
//! machine.
//!
//! A node judges its sessions anew when a presence moves a word a
//! session is made of, and passes any other word on as said. It asks
//! which words those are here ([`read`]), where they are read, and
//! `Said`'s are asked of the struct itself: a word it comes to
//! read is among them from the build that reads it, with no list
//! beside it to fall behind.

use std::sync::OnceLock;

use serde::Deserialize;
use serde::de::value::Error;
use serde::de::{Deserializer, Error as _, Visitor};

use super::Said;

/// The field of a presence carried from another machine that a link writes
/// the session's held id into, as that machine's holder keeps it.
pub const HELD_AS: &str = "heldAs";

/// The field of a presence carried from another machine that a link writes
/// the session's starter into, as that machine's node's book of starts
/// names it.
pub const STARTED_BY_AS: &str = "startedByAs";

/// The field of a presence carried from another machine that a link
/// writes `true` into where that machine's node says, by its book of
/// starts, that the session is a rehearsal, and leaves out where it
/// says nothing. No session says it of itself: a node strikes it
/// from what a worker presents.
pub const REHEARSAL_AS: &str = "rehearsalAs";

/// The field of a presence carried from another machine that the link
/// which sends it writes what the session's holder counts into: how many
/// terminals are `joined` to it now and, while none is, the
/// `unjoined_since` it says.
pub const JOINED_AS: &str = "joinedAs";

/// The field of a presence carried from another machine that a link
/// writes the holds its session stood in before into, newest first,
/// as that machine's node keeps them.
pub const HELD_BEFORE_AS: &str = "heldBeforeAs";

/// The field of a presence carried from another machine that a link
/// writes what that machine's node says of its session's return
/// after a boot into, without that node's own sentence.
pub const RETURNING_AS: &str = "returningAs";

/// The field of a presence carried from another machine that a link
/// writes the holds on other machines into which that machine's
/// node's book of starts names the session's cell as starting, each
/// by its machine and its held id. No session is made of it: a link's
/// end reads it to judge a worker's word of a starter, and nothing
/// else does.
pub const STARTED_ON_AS: &str = "startedOnAs";

/// The words read of a presence beside those [`Said`] names: its
/// mission, its owner's process and its wake file, and what a link
/// writes.
const BY_HAND: [&str; 9] = [
    "mission",
    "owner",
    "wake",
    HELD_AS,
    STARTED_BY_AS,
    REHEARSAL_AS,
    JOINED_AS,
    HELD_BEFORE_AS,
    RETURNING_AS,
];

/// Every word of a presence that a session is made of, or that says
/// which hold is its own: those `Said` names, as a presence says
/// them, and those read by hand.
pub fn read() -> &'static [&'static str] {
    static READ: OnceLock<Vec<&'static str>> = OnceLock::new();
    READ.get_or_init(|| said().iter().chain(&BY_HAND).copied().collect())
}

/// The words [`Said`] reads, as a presence says them: the fields
/// serde is told of when one is read.
fn said() -> &'static [&'static str] {
    let mut named: &'static [&'static str] = &[];
    // Nothing is read: the naming ends in the error that says so.
    let _ = Said::deserialize(Named(&mut named));
    named
}

/// A reader that reads nothing, and keeps the fields the struct
/// asked of it says it has.
struct Named<'a>(&'a mut &'static [&'static str]);

impl<'de> Deserializer<'de> for Named<'_> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error::custom("only a struct's fields are named"))
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        fields: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Error> {
        *self.0 = fields;
        Err(Error::custom("its fields are named, and nothing is read"))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map enum identifier ignored_any
    }
}
