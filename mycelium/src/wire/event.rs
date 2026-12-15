//! A change of the sessions or the messages a watch hears, as the
//! node sends it down the watch, and how a watcher reads one of a
//! kind a later build sends.

use serde::de::{Error as _, IgnoredAny, MapAccess};
use serde::{Deserialize, Serialize};

use crate::record::{Message, Session};

/// A change, as a watch sends it. A later build may send a kind this
/// one doesn't know, which this one reads as [`Event::Otherwise`]
/// rather than failing to read the line: a watcher that can't read a
/// line of its watch has lost the watch, and a watch outlives the
/// build its watcher started on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Event {
    /// Every session, replacing what the client held.
    SessionsChanged {
        /// All of them.
        sessions: Vec<Session>,
    },
    /// One session, new or changed.
    SessionChanged {
        /// As it now stands, boxed since a session is far larger than
        /// any other event.
        session: Box<Session>,
    },
    /// A session is gone from the mesh.
    SessionForgotten {
        /// Its id.
        id: String,
    },
    /// The latest messages, replacing what the client held.
    MessagesChanged {
        /// Oldest first.
        messages: Vec<Message>,
    },
    /// A message went to a group the watch hears.
    Message {
        /// The message, boxed so each event a watcher's backlog holds is
        /// no larger than a session's.
        message: Box<Message>,
    },
    /// Of a kind this reader doesn't know, and nothing of what it said.
    Otherwise,
}

/// The kinds this build reads, as each is written: all but
/// [`Event::Otherwise`], which no node sends.
const KNOWN: [&str; 5] = [
    "SessionsChanged",
    "SessionChanged",
    "SessionForgotten",
    "MessagesChanged",
    "Message",
];

/// What [`Event::SessionsChanged`] holds, as it is read.
#[derive(Deserialize)]
struct Sessions {
    /// All of them.
    sessions: Vec<Session>,
}

/// What [`Event::SessionChanged`] holds, as it is read.
#[derive(Deserialize)]
struct Changed {
    /// As it now stands.
    session: Box<Session>,
}

/// What [`Event::SessionForgotten`] holds, as it is read.
#[derive(Deserialize)]
struct Forgotten {
    /// Its id.
    id: String,
}

/// What [`Event::MessagesChanged`] holds, as it is read.
#[derive(Deserialize)]
struct Messages {
    /// Oldest first.
    messages: Vec<Message>,
}

/// What [`Event::Message`] holds, as it is read.
#[derive(Deserialize)]
struct Sent {
    /// The message.
    message: Box<Message>,
}

/// Reads an event off its line as it comes, holding none of it whole
/// first: a kind is written as its name over what it holds, and one
/// this build doesn't know may be written as its name alone.
struct Read;

impl<'de> serde::de::Visitor<'de> for Read {
    type Value = Event;

    fn expecting(&self, says: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        says.write_str("one kind of event")
    }

    /// A name alone: a kind this build doesn't know. Each it knows
    /// holds something, so its name alone is no event.
    fn visit_str<E: serde::de::Error>(self, kind: &str) -> Result<Event, E> {
        if KNOWN.contains(&kind) {
            return Err(E::custom(format_args!("{kind} holds nothing")));
        }
        Ok(Event::Otherwise)
    }

    /// One name over what it holds. What a kind this build doesn't
    /// know holds is read past, whatever it is; one it knows whose
    /// body it can't read fails, as it did, and so does a line that
    /// names no kind. One that names more than one is refused by the
    /// reader of the line, which takes no map read short of its end.
    fn visit_map<A: MapAccess<'de>>(self, mut said: A) -> Result<Event, A::Error> {
        let Some(kind) = said.next_key::<String>()? else {
            return Err(A::Error::custom("an event names its kind"));
        };
        Ok(match kind.as_str() {
            "SessionsChanged" => {
                let Sessions { sessions } = said.next_value()?;
                Event::SessionsChanged { sessions }
            }
            "SessionChanged" => {
                let Changed { session } = said.next_value()?;
                Event::SessionChanged { session }
            }
            "SessionForgotten" => {
                let Forgotten { id } = said.next_value()?;
                Event::SessionForgotten { id }
            }
            "MessagesChanged" => {
                let Messages { messages } = said.next_value()?;
                Event::MessagesChanged { messages }
            }
            "Message" => {
                let Sent { message } = said.next_value()?;
                Event::Message { message }
            }
            _ => {
                said.next_value::<IgnoredAny>()?;
                Event::Otherwise
            }
        })
    }
}

impl<'de> Deserialize<'de> for Event {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        said.deserialize_any(Read)
    }
}
