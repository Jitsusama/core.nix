//! The runs a machine's node turned away for want of cores or memory,
//! as that node counts them and as another machine's node reads them.
//!
//! A run that no machine in reach has the cores or the memory for now
//! is sent nowhere, and its asker asks again later. No machine's
//! queue shows such a run, so whatever weighs whether the machines
//! that cost money carry their work ([`crate::balance`]) would read a
//! realm whose runs wait as one with cores to spare. The node asked
//! counts each run it turns away so, and says the count with its
//! machine's facts.
//!
//! It is a node's own count, kept in its memory alone: one that
//! starts again says none until it turns a run away again. A run no
//! node answered is counted by none.

use serde::{Deserialize, Serialize};

/// The runs a machine's node turned away for want of cores or memory
/// and has placed nowhere since, each asked again lately enough to
/// wait still. The machine's own word of itself.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waited {
    /// How many runs wait so.
    pub runs: u32,
    /// The cores those runs named, summed; a run that names none adds
    /// none.
    pub cores: u32,
    /// The second the one that has waited longest was first turned
    /// away, in whole seconds since 1970 began, by its node's clock.
    pub since: i64,
    /// How many of them were turned away for memory held and not for
    /// cores taken; left out where none.
    #[serde(default, skip_serializing_if = "is_none")]
    pub for_memory: u32,
}

/// Whether `count` is nought, and so left out.
fn is_none<T: Default + PartialEq>(count: &T) -> bool {
    *count == T::default()
}

/// What another node said of the runs it turned away, or none where
/// the word is in no shape known here or counts no run: so a newer
/// node's word costs its record only this, never the whole machine.
/// A key this build doesn't know is passed over. It is held boxed,
/// as a record's other rare words are, so a record of a machine that
/// says none pays a pointer for it.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<Waited>>, D::Error> {
    let said = crate::heard::misread::word("waited", said)?;
    let heard = crate::heard::misread::mapped::<Box<Waited>>("waited", said);
    Ok(heard.filter(|waited| waited.runs > 0))
}
