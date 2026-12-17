//! What a wait says of the attachments it counts past the size a
//! worker given a quest only to read is sent: how many they are and
//! what they weigh, since a wait for a worker sent them whole, as
//! one given a session is, lasts as long as they take to cross.

use std::collections::BTreeMap;
use std::io;

use serde::Serialize;

use super::super::exchange::{Places, READER_LARGEST, is_attachment};
use super::super::ledger::shared_of;
use super::super::settle::State;

/// The attachments past [`READER_LARGEST`] that a wait counted, as
/// its line's keys: neither where it counted none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Heavy {
    /// How many there are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_attachments: Option<usize>,
    /// How long they are, together, in bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_attachment_bytes: Option<u64>,
}

/// How long each attachment of a quest past [`READER_LARGEST`] is,
/// by key.
pub(super) struct Sizes(BTreeMap<String, u64>);

impl Sizes {
    /// Those among `own`, quest `quest`'s files here, each as long as
    /// its ledger last saw it, or as it stands now where the ledger
    /// saw none so long, as what stays home from a reader is judged
    /// ([`super::super::exchange::home_from_a_reader`]).
    pub(super) fn of(
        places: &Places,
        quest: &str,
        own: &BTreeMap<String, State>,
    ) -> io::Result<Self> {
        let ledger = places.ledgers().hold(quest)?.ledger;
        let shared = places.quest(quest, &ledger);
        let large = |len: &u64| *len > READER_LARGEST;
        let len = |key: &String| {
            let seen = ledger.files.get(key).and_then(|entry| entry.seen);
            let stands = || shared.seen_of(&shared_of(key)?).ok().flatten();
            let seen = seen.map(|seen| seen.len).filter(large);
            seen.or_else(|| stands().map(|seen| seen.len).filter(large))
        };
        let attached = own.keys().filter(|key| is_attachment(key));
        let attached = attached.filter_map(|key| Some((key.clone(), len(key)?)));
        Ok(Self(attached.collect()))
    }

    /// What of them a wait that counts the files `here` counted.
    pub(super) fn among(&self, here: &BTreeMap<String, State>) -> Heavy {
        let counted = || self.0.iter().filter(|(key, _)| here.contains_key(*key));
        let files = counted().count();
        let bytes: u64 = counted().map(|(_, len)| len).sum();
        Heavy {
            large_attachments: (files > 0).then_some(files),
            large_attachment_bytes: (files > 0).then_some(bytes),
        }
    }
}
