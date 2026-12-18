//! What is asked of a session's entries, and of a recall, by an asker
//! of this machine and by the end of a link for the machine at its
//! other end, and what a node says of the entries as its reader says
//! them.

use serde::{Deserialize, Serialize};

/// A recall the end of a link asks its node for the machine at the
/// link's other end, for [`super::Request::Recall`].
///
/// Search what this machine's sessions wrote, as the node of the
/// linked machine `from` asks for the person, answered
/// [`super::Response::Recalled`] by this machine's reader alone: a node
/// asks no other machine on. Only the end of the link to `from`
/// is to ask it. The request proves nothing of who asks, so a
/// node answers it only where it keeps which machine made it and
/// would take a start the same asker relayed in these words as
/// that maker's ([`super::Request::Relayed`]). A machine that keeps no
/// maker answers none, so no agents' machine is answered what the
/// sessions of the person's own machine wrote. A variant of its own: a
/// node too old to know it refuses it whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecallFor {
    /// The machine whose node asks.
    pub from: String,
    /// The recall, as the daemon interface's `recall` names its
    /// `sessions`, `most` and `within`. The node that answers holds
    /// it to a recall's bounds itself, whatever the node that asked
    /// read of it.
    #[serde(deserialize_with = "super::words::word")]
    pub asked: serde_json::Value,
    /// Whether the link's key proved `from` the machine asking, said
    /// by the link's end. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proven: bool,
    /// Whether `from` is the machine kept as having made this one,
    /// said by the link's end. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub made: bool,
}

/// The entries the end of a link asks its node for the machine at
/// the link's other end, for [`super::Request::EntriesFor`]: say
/// the entries of the log a session on this machine writes, as the
/// node of the linked machine `from` asks for the person, answered
/// as [`super::Request::Entries`] is, by this machine's reader
/// alone: a node asks no other machine on. Only the end of the
/// link to `from` is to ask it. The request proves nothing of who
/// asks, so a node answers it only where it would answer a recall
/// asked in these words ([`super::Request::Recall`]): the machine
/// it reads as its maker, and no other. A variant of its own: a
/// node too old to know it refuses it whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntriesFor {
    /// The machine whose node asks.
    pub from: String,
    /// The entries asked, as [`super::Request::Entries`] names them. The
    /// node that answers holds them to an ask's shape itself,
    /// whatever the node that asked read of them.
    pub asked: Entries,
    /// Whether the link's key proved `from` the machine asking, said
    /// by the link's end. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proven: bool,
    /// Whether `from` is the machine kept as having made this one,
    /// said by the link's end. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub made: bool,
}

/// The entries the end of a link asks its node for a session on the
/// machine at the link's other end, for [`super::Request::EntriesAs`]:
/// what [`EntriesFor`] asks for the person, asked as the session
/// `asker`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntriesAs {
    /// The machine whose node asks.
    pub from: String,
    /// The session that asks, by its id, as the node of the machine
    /// it runs on proved it. It is read only as an id a session is
    /// said by ([`super::Asked::is_a_session`]): left out, said
    /// twice or in any other shape, the line is no request, so
    /// nothing is left of it to answer as the person's.
    #[serde(deserialize_with = "an_asker")]
    pub asker: String,
    /// The entries asked, as [`super::Request::Entries`] names them.
    /// The node that answers holds them to an ask's shape itself,
    /// whatever the node that asked read of them.
    pub asked: Entries,
    /// Whether the link's key proved `from` the machine that asks
    /// for `asker`, as the link's end says it. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proven: bool,
    /// Whether `from` is kept as the machine that made this one, as
    /// the link's end says it. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub made: bool,
    /// Whether `from`'s node judged `asker` to run looser than
    /// strictly fenced, as the link's end passes that node's word
    /// on. Left out when not. The node that answers weighs it only
    /// of a machine the link proved, and then reads `asker` any
    /// session it keeps and not only one `asker` started.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub looser: bool,
}

/// Reads the session that asks ([`EntriesAs::asker`]).
///
/// # Errors
///
/// Where what is said is no text, or text in no id's shape.
fn an_asker<'de, D: serde::Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    let id = String::deserialize(said)?;
    if super::Asked::is_a_session(&id) {
        return Ok(id);
    }
    let shape = "the session that asks is said by its id";
    Err(serde::de::Error::custom(shape))
}

/// The entries asked of a session's log, for [`super::Request::Entries`].
///
/// Say the entries of the log a session writes, as the reader
/// of the machine that runs it says them: this machine's, or
/// that of another machine, asked over the link that reaches
/// it. Answered [`super::Response::Entering`], which names
/// that machine, and then an [`Entered`] a line until one ends
/// it. Only the person's own login is answered. An asker that
/// hangs up, or says anything more, ends the reader.
/// A variant of its own: a node too old to know it refuses it
/// whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entries {
    /// The session, by its id.
    pub session: String,
    /// The entry its asker holds the log up to, by its id, so only
    /// what was written after it is said. Left out for the whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Whether its asker stays for each entry written after those
    /// the log holds, for as long as one ask is answered. The
    /// reader is handed the word and is what stays. Left out when
    /// not, so a node from before the word reads an ask that
    /// follows nothing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub follow: bool,
    /// How many of the last entries its asker wants of those the
    /// ask would be said, so a long log is read from its end back, a
    /// page at a time. The reader is handed the word and is what
    /// counts. Left out for all of them, so a node from before the
    /// word reads an ask for the whole. Any whole number is read
    /// ([`Self::count`]).
    #[serde(
        default,
        deserialize_with = "Entries::count",
        skip_serializing_if = "Option::is_none"
    )]
    pub last: Option<u32>,
    /// The entry its asker wants only what was written before, by
    /// its id: the page before the one that began with it. Left out
    /// for what the log holds to its end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// Whether its asker wants each entry in the reader's lighter
    /// form, which the reader alone knows. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lean: bool,
}

impl Entries {
    /// How many `said` says, any whole number of it held to what the
    /// field holds: one below nought as nought and one past its most
    /// as its most. Neither is a count a node takes, so a count out
    /// of range is refused in the range's own words whatever its
    /// size, and never as a line that couldn't be read.
    ///
    /// # Errors
    ///
    /// Where what is said is no number, or one written with a
    /// fraction, an exponent or a sign that is neither below
    /// nought nor past the field's most.
    fn count<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<u32>, D::Error> {
        let Some(said) = Option::<serde_json::Number>::deserialize(said)? else {
            return Ok(None);
        };
        if let Some(count) = said.as_u64() {
            return Ok(Some(u32::try_from(count).unwrap_or(u32::MAX)));
        }
        if said.as_i64().is_some() {
            return Ok(Some(0));
        }
        // What is left is written with a fraction or an exponent,
        // or is past what a whole number's own reading holds.
        let most = f64::from(u32::MAX);
        match said.as_f64() {
            Some(count) if count < 0.0 => Ok(Some(0)),
            Some(count) if count > most => Ok(Some(u32::MAX)),
            _ => Err(serde::de::Error::custom("a count is a whole number")),
        }
    }
}

/// What a node says of a session's entries as its reader says them,
/// and then how that ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Entered {
    /// Bytes the reader wrote, in base64: a line it wrote goes over
    /// as many of these as hold it. Before a [`Self::Cut`] or a
    /// [`Self::Failed`], what was sent after the last line break is
    /// no line.
    Out(String),
    /// Nothing was sent for a while to an ask that follows
    /// ([`Entries::follow`]), said by the node that runs the
    /// reader, and nothing ended: more may follow. An ask that
    /// follows nothing is never said it.
    Quiet,
    /// The reader ended well, having said all it had to. To an ask
    /// that follows, it says the entries were not followed: a
    /// reader that follows doesn't end of itself, and a node or
    /// a reader from before the word reads none of it.
    Ended,
    /// The node ended the reader at a bound of its own, and why:
    /// `after` is the id of the entry to ask again after, the last
    /// it sent whole or, of an ask that follows to which it sent
    /// none, the one that ask named.
    Cut {
        /// The entry to ask again after, by its id. Left out of an
        /// ask that follows which named none and was sent none:
        /// the whole is asked again.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<String>,
        /// Which bound, in a line that says to ask again.
        why: String,
    },
    /// The reader couldn't be run, said a line past what the node
    /// holds, ended badly or, of an ask that follows nothing, was
    /// ended at a bound before the node had sent an entry whole,
    /// and why.
    Failed(String),
}

impl Entered {
    /// Whether nothing follows it.
    #[must_use]
    pub fn ends(&self) -> bool {
        !matches!(self, Self::Out(_) | Self::Quiet)
    }
}
