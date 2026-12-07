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
/// handed what the first made. What is kept is what the last to ask
/// read, not the newest: one that read before another and asks after
/// it has its older records made again and kept, and the next ask
/// makes the newer once more. Each is still handed records of what it
/// read; the cost is the makings.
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

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use serde_json::json;

    use super::super::{key, record};
    use super::*;

    /// What `made` hands for `of`, each an id and the step its record
    /// says, every record made counted in `makes`.
    fn asked(
        made: &Made<(&'static str, &'static str)>,
        of: &[(&'static str, &'static str)],
        makes: &Cell<u32>,
    ) -> BTreeMap<String, Record> {
        let of = of.iter().map(|one| (one.0.to_owned(), *one));
        made.records(of, |(id, step)| {
            makes.set(makes.get() + 1);
            let fields = json!({"step": step});
            (key("session", id), record("session", id, 1, fields))
        })
    }

    #[test]
    fn a_record_is_made_again_only_where_what_it_is_made_of_moved() {
        let (made, makes) = (Made::default(), Cell::new(0));
        let first = asked(&made, &[("a", "one"), ("b", "one")], &makes);
        assert_eq!(makes.get(), 2, "each is made");
        let again = asked(&made, &[("a", "one"), ("b", "one")], &makes);
        assert_eq!(
            (again, makes.get()),
            (first.clone(), 2),
            "then handed as made"
        );
        let moved = asked(&made, &[("a", "two"), ("b", "one")], &makes);
        assert_eq!(makes.get(), 3, "the one that moved alone is made again");
        assert_eq!(
            moved["session:a"].value()["step"],
            json!("two"),
            "and says what it is made of now"
        );
        assert_eq!(
            moved["session:b"], first["session:b"],
            "the other as it was"
        );
        let back = asked(&made, &[("a", "one"), ("b", "one")], &makes);
        assert_eq!(
            (back, makes.get()),
            (first, 4),
            "one moved back is made again, of what it is made of now"
        );
    }

    // Round 000148 on the change that kept the sessions' records, 7
    // December: every ask still copied the bytes of each record kept,
    // moved or not, for the build to compare and throw away.
    #[test]
    fn a_kept_record_is_handed_as_the_bytes_held_and_no_copy() {
        let (made, makes) = (Made::default(), Cell::new(0));
        let first = asked(&made, &[("a", "one")], &makes);
        let again = asked(&made, &[("a", "one")], &makes);
        assert_eq!(makes.get(), 1, "it is made once");
        assert!(
            std::ptr::eq(first["session:a"].as_str(), again["session:a"].as_str()),
            "and each ask is handed the very bytes kept, copied for neither"
        );
    }

    #[test]
    fn one_no_longer_asked_for_is_let_go() {
        let (made, makes) = (Made::default(), Cell::new(0));
        asked(&made, &[("a", "one"), ("b", "one")], &makes);
        let fewer = asked(&made, &[("b", "one")], &makes);
        assert_eq!(
            fewer.keys().collect::<Vec<_>>(),
            ["session:b"],
            "only what is asked for is handed"
        );
        asked(&made, &[("a", "one"), ("b", "one")], &makes);
        assert_eq!(
            makes.get(),
            3,
            "and one that went and came back is made anew, not kept meanwhile"
        );
    }
}
