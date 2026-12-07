//! Each record of a kind as it was last made, kept with what it was
//! made of, and handed to every ask until that moves.
//!
//! A record is made of a value and written as its bytes, and one that
//! carries a digest of itself is written once more for that. A kind
//! told often whose records mostly stand, as the sessions' do while
//! one presence of hundreds moves, made every one of them again at
//! each build (7 December). So what each was made of is kept beside
//! it, and one made of the very same is handed out as it is.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, PoisonError};

use serde_json::Value;

use super::Record;

/// One record as last made.
struct Kept<Of> {
    /// What it was made of.
    of: Of,
    /// Its key.
    key: String,
    /// The record.
    record: Record,
}

/// A kind's records as last made, each by its id, held while the next
/// are made, so two asking at once take turns and the second is
/// handed what the first made.
pub struct Made<Of>(Mutex<HashMap<String, Kept<Of>>>);

impl<Of> Default for Made<Of> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<Of: PartialEq> Made<Of> {
    /// The record of each of `of`, an id and what its record is made
    /// of, by the record's key: the one kept under that id where it
    /// was made of the very same, and else what `make` makes of it,
    /// the key and the record, which is kept in its stead. `make`
    /// reads nothing but what it is given, so a record kept says what
    /// one made now would. One kept under an id that is not among
    /// `of` is let go, so no more are held than the kind has now.
    pub fn records(
        &self,
        of: impl IntoIterator<Item = (String, Of)>,
        make: impl Fn(&Of) -> (String, Value),
    ) -> BTreeMap<String, Record> {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = HashMap::with_capacity(kept.len());
        let mut records = BTreeMap::new();
        for (id, of) in of {
            let one = match kept.remove(&id) {
                Some(one) if one.of == of => one,
                _ => {
                    let (key, value) = make(&of);
                    let record = Record::from(value);
                    Kept { of, key, record }
                }
            };
            records.insert(one.key.clone(), one.record.clone());
            next.insert(id, one);
        }
        *kept = next;
        records
    }
}
