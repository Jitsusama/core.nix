//! A sprout's line that says `typed` so that nothing of it is kept.
//!
//! What a session says the person typed rides its sprout as one
//! key, `typed`, and no start is refused for it
//! ([`crate::wire::Typed`]). A line that said the key twice was
//! refused whole all the same, by the read every key of a sprout
//! goes through, which takes none twice; and one that said it in a
//! shape this build doesn't write was read as saying nothing, with
//! nothing said of that.
//!
//! So a sprout's line is read here first, key by key, each value
//! as its bytes stood. Said twice, the key is taken out of the
//! line, since two readers would keep either, and every other key
//! is handed on with its value's bytes as written: each is still
//! held to all it was held to, one said twice among them. And the
//! node's log is owed a line where the key was said and nothing of
//! it is read ([`unkept`]), said as the line is read, whatever
//! becomes of the sprout after.
//!
//! A line that names a secret's value where a line says its kind
//! ([`crate::link::secret::named_in`]) is no sprout's, and is
//! handed on untouched and copied nowhere.

use std::fmt;

use serde::Deserialize;
use serde::de::{Deserializer, IgnoredAny, MapAccess, Visitor};
use serde_json::value::RawValue;

use super::secret;
use crate::wire::Request;

/// The word a sprout's ask opens with, at either socket.
const SPROUT: &str = "Sprout";

/// The key that says what was typed.
const TYPED: &str = "typed";

/// The node's own socket, as a line of its log names it.
const OWN: &str = "the node's own socket";

/// How a sprout's line said `typed`, as far as its keys tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Said {
    /// Not at all or as `null`, or the line is no sprout's.
    Nothing,
    /// Once.
    Once,
    /// More than once: the line handed on says it not at all.
    Twice,
}

/// The keys of a sprout's ask in the order written, each beside its
/// value's bytes as written; none where the line is not one ask
/// that opens with [`SPROUT`].
struct Line(Option<Vec<(String, Box<RawValue>)>>);

impl<'de> Deserialize<'de> for Line {
    fn deserialize<D: Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        struct Asks;

        impl<'de> Visitor<'de> for Asks {
            type Value = Line;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an ask, a word and what it says")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut said: A) -> Result<Line, A::Error> {
                let (mut keys, mut words) = (None, 0_usize);
                while let Some(word) = said.next_key::<String>()? {
                    words += 1;
                    if word == SPROUT {
                        keys = Some(said.next_value::<Keys>()?.0);
                    } else {
                        said.next_value::<IgnoredAny>()?;
                    }
                }
                Ok(Line(keys.filter(|_| words == 1)))
            }
        }

        said.deserialize_map(Asks)
    }
}

/// What a sprout says, key by key ([`Line`]).
struct Keys(Vec<(String, Box<RawValue>)>);

impl<'de> Deserialize<'de> for Keys {
    fn deserialize<D: Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        struct Each;

        impl<'de> Visitor<'de> for Each {
            type Value = Keys;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("what a sprout says, key by key")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut said: A) -> Result<Keys, A::Error> {
                let mut keys = Vec::new();
                while let Some(key) = said.next_key::<String>()? {
                    keys.push((key, said.next_value::<Box<RawValue>>()?));
                }
                Ok(Keys(keys))
            }
        }

        said.deserialize_map(Each)
    }
}

/// `line`, a client's ask as it wrote it, as its own read is handed
/// it, and how it said `typed` where it is a sprout's: the line as
/// it stood, but one that said the key twice, which is handed on
/// without it and with every other key as written. A line that
/// doesn't read here is handed on as it stood, for its own read to
/// say why.
pub(super) fn read(line: String) -> (String, Said) {
    // No line says the key without these bytes, or without an
    // escape that may spell a letter of it, so most are read once,
    // by their own read alone.
    let may_say = line.contains("\"typed\"") || line.contains("\\u");
    if !may_say || crate::link::secret::named_in(&line) {
        return (line, Said::Nothing);
    }
    let Ok(Line(Some(keys))) = serde_json::from_str::<Line>(&line) else {
        return (line, Said::Nothing);
    };
    let mut typed = keys.iter().filter(|(key, _)| key == TYPED);
    let (first, second) = (typed.next(), typed.next());
    match (first, second) {
        (None, _) => (line, Said::Nothing),
        (Some((_, value)), None) if value.get() == "null" => (line, Said::Nothing),
        (Some(_), None) => (line, Said::Once),
        (Some(_), Some(_)) => (without_typed(&keys), Said::Twice),
    }
}

/// A sprout's line that says each of `keys` but `typed`, in the
/// order and the bytes written.
fn without_typed(keys: &[(String, Box<RawValue>)]) -> String {
    let mut line = format!("{{\"{SPROUT}\":{{");
    let kept = keys.iter().filter(|(key, _)| key != TYPED);
    for (nth, (key, value)) in kept.enumerate() {
        if nth > 0 {
            line.push(',');
        }
        line.push_str(&serde_json::Value::String(key.clone()).to_string());
        line.push(':');
        line.push_str(value.get());
    }
    line.push_str("}}");
    line
}

/// The line a node's log is owed of a sprout at the socket `at`
/// names, whose line `said` what was typed, where its read `kept`
/// none of that: said twice, or once in no shape this build reads.
/// None where it said nothing or what it said was read.
pub(super) fn unkept(said: Said, kept: bool, at: &str) -> Option<String> {
    let why = match said {
        Said::Twice => "its line said it twice, and two readers would keep either",
        Said::Once if !kept => "what its line said is no shape this node reads",
        Said::Once | Said::Nothing => return None,
    };
    Some(format!(
        "a sprout at {at} said what was typed, and none of it is kept: {why}; it goes on as \
         one that said nothing typed"
    ))
}

/// The request `line` says at the node's own socket
/// ([`secret::request_said`]), a sprout's read here first, and its
/// log told what of `typed` that read keeps none of ([`unkept`]).
pub(super) fn request_said(line: String) -> Result<Request, String> {
    let (line, typed) = read(line);
    let request = secret::request_said(line);
    if let Ok(Request::Sprout(asked)) = &request
        && let Some(unkept) = unkept(typed, asked.typed.is_some(), OWN)
    {
        said!("{unkept}");
    }
    request
}
