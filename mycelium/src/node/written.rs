//! What one making of the cells and the networks wrote as records,
//! kept for the next. A model is made of every session at each word
//! the networks read of any one, and that word changes few of the
//! cells and networks it makes. A record is a cell or a network
//! written as JSON, which costs many times what telling two of them
//! apart does. So each is kept beside the record written of it, and
//! the next making writes only one that differs or was heard since:
//! every other record is the very one kept, which a build after it
//! takes as unchanged with none of its bytes compared.
//!
//! What is kept is never changed: a record said again by another
//! road (`MadeOnce::still`) is said so in the records a making
//! gave, not here, so one kept is always the one its cell or
//! network was written as.

use std::collections::{BTreeMap, HashMap};

use crate::daemon;

/// The cells or the networks one making wrote, each by its record's
/// key with the record written of it.
pub(super) struct Written<T>(HashMap<String, (T, daemon::Record)>);

impl<T> Default for Written<T> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl<T: PartialEq> Written<T> {
    /// Each of `made` as its record, by the key `keyed` gives it,
    /// heard when `heard` says it was, and all of them kept for the
    /// making after: the very record `last` kept of one that is what
    /// it was then, heard when it was then, and for any other the
    /// record `write` makes of it.
    pub(super) fn records(
        made: impl Iterator<Item = T>,
        last: &Self,
        keyed: impl Fn(&T) -> String,
        heard: impl Fn(&T) -> i64,
        write: impl Fn(&T, i64) -> daemon::Record,
    ) -> (BTreeMap<String, daemon::Record>, Self) {
        // As many as the last making kept, near enough.
        let mut kept = HashMap::with_capacity(last.0.len());
        let records = made
            .map(|one| {
                let (key, heard) = (keyed(&one), heard(&one));
                let record = match last.0.get(&key) {
                    Some((was, record)) if *was == one && record.heard() == heard => record.clone(),
                    _ => write(&one, heard),
                };
                kept.insert(key.clone(), (one, record.clone()));
                (key, record)
            })
            .collect();
        (records, Self(kept))
    }
}
