//! How the holds of a machine follow the harness laid for its
//! sessions, as its node says it and as another machine's node
//! reads it.
//!
//! One hold of a worker machine follows a newly laid harness first,
//! and where it doesn't come back its node stops the lay there:
//! every other session runs on the harness it had
//! (`crate::node::worker`, its `own/first.rs`). The node said so in
//! its log and to each hold it refused, and to nobody else, so a
//! machine sat on an old harness unseen. It says it with its
//! machine's facts, read at each measure from what it keeps beside
//! its holds, and the machine's record and its sensed line carry it
//! to whoever follows a harness laid there.
//!
//! It is the node's word alone, and only a node whose sessions run
//! as another account than its own keeps anything of a lay: any
//! other says nothing, as measuring does and a node too old to say.
//! Why a lay stopped is one of the node's own words and never its
//! sentence, which stays in that machine's log: a record is read on
//! every machine of its realm.

use serde::{Deserialize, Serialize};

/// How a lay stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// A harness is laid and no hold has gone first on it.
    Laid,
    /// One hold went first and nothing is known of it yet.
    Waiting,
    /// The first came back, so every hold that asks is named its
    /// start.
    Followed,
    /// The first didn't come back, so no other hold follows it.
    Stopped,
}

/// Why a lay stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Why {
    /// The first hold ended before its session was present again.
    Ended,
    /// Its holder began a program since, and its session wasn't
    /// present from it.
    Absent,
    /// Its holder couldn't start the program named for it.
    Unstarted,
}

/// How a machine's holds follow the harness the link its sessions
/// start under names. The machine's node's own word of itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lay {
    /// How it stands.
    pub state: State,
    /// The hold that went first on it; none where none has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<String>,
    /// When that hold went, as an RFC 3339 time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// Why it stopped, where it did and the node has a word for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<Why>,
}

/// What another node said of a machine's lay, or none where the word
/// is in no shape known here: a state or a cause this build has no
/// word for, a cause beside a lay that didn't stop, a hold that is
/// no hold's id and a time that is none among them. So a newer
/// node's word costs its record only this, never the whole machine,
/// and no words a machine chose are said on as a hold's name. It is
/// held boxed, as a record's other rare words are.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<Lay>>, D::Error> {
    let said = crate::heard::misread::word("lay", said)?;
    let heard: Option<Box<Lay>> = crate::heard::misread::mapped("lay", said);
    let timed = |at: &str| at.parse::<jiff::Timestamp>().is_ok();
    let whole = |lay: &Lay| {
        (lay.why.is_none() || lay.state == State::Stopped)
            && lay.hold.as_deref().is_none_or(crate::hold::is_an_id)
            && lay.at.as_deref().is_none_or(timed)
    };
    if heard.as_deref().is_some_and(|lay| !whole(lay)) {
        crate::heard::misread::note("lay");
        return Ok(None);
    }
    Ok(heard)
}
