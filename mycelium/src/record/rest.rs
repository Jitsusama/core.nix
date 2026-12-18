//! The fields of a message this build names no field for, held as a
//! short run. A node holds every message of the last day, and about
//! half of them say one such field or two: the worker that carried
//! it, who it was heard from. A map by name keeps room for eleven
//! fields once it has held one, some 630 bytes, emptied or not; a
//! run holds a place of 48 for each field it says, and nothing where
//! a message says none.

use std::fmt;

use serde_json::Value;

/// A message's other fields, each once, in the order of their names:
/// what a map by name holds, and written, compared and said to a
/// reader of a log as one is.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Rest(Box<[(Box<str>, Value)]>);

impl Rest {
    /// What the field `name` says, if the message says one.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Value> {
        let at = place_of(&self.0, name).ok()?;
        self.0.get(at).map(|(_, word)| word)
    }

    /// The fields, each with its word, in the order of their names.
    fn fields(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.0.iter().map(|(name, word)| (&**name, word))
    }
}

/// Where `name` lies among `fields`, held in the order of their names,
/// or where it would.
fn place_of(fields: &[(Box<str>, Value)], name: &str) -> Result<usize, usize> {
    fields.binary_search_by(|(held, _)| (**held).cmp(name))
}

impl FromIterator<(String, Value)> for Rest {
    /// The fields said, in whatever order, the last word of one said
    /// more than once. They are sorted once, never moved a field at
    /// a time, so many said in no order cost what a map costs.
    fn from_iter<I: IntoIterator<Item = (String, Value)>>(said: I) -> Self {
        let held = |(name, word): (String, Value)| (name.into_boxed_str(), word);
        let mut fields: Vec<(Box<str>, Value)> = said.into_iter().map(held).collect();
        // A sort that keeps one name's words in the order they were
        // said, so the last of them is its last word.
        fields.sort_by(|(one, _), (other, _)| one.cmp(other));
        fields.dedup_by(|(name, later), (kept, word)| {
            let again = name == kept;
            if again {
                std::mem::swap(word, later);
            }
            again
        });
        Self(fields.into_boxed_slice())
    }
}

impl serde::Serialize for Rest {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_map(self.fields())
    }
}

impl fmt::Debug for Rest {
    fn fmt(&self, says: &mut fmt::Formatter<'_>) -> fmt::Result {
        says.debug_map().entries(self.fields()).finish()
    }
}
