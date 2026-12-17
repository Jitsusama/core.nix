//! A name many rows bear, kept once: a session's id, a model, a quest, a
//! budget. A session spends in many hours and a model in most, so a
//! picture of every hour a history holds bears each name thousands of
//! times. With each row's names text of its own, and a window's turns held
//! twice while they were labelled, a test's process on a Mac stood at
//! 372 MB after one pass over 263,634 hour rows on 12 December; as one
//! text every bearer points at, a row holds a pointer for each, and the
//! same process stood at 210 MB. `examples/picture_memory.rs` takes the
//! figure again.
//!
//! A `Name` reads as the text it is: it compares, sorts, hashes and
//! prints as that text, so code that only reads a name takes it as a
//! `&str`. Giving one to another bearer copies the pointer, never the
//! text. `Names` is a keeper: the same text asked of it twice comes back
//! as the one name. The kept hours have a keeper and each window read has
//! another, for what it reads beside the hours, so a text both are asked
//! for (a session a run or a bill names, a model a bill names) is held
//! once by each, not once in all.

use std::borrow::Borrow;
use std::collections::HashSet;
use std::fmt;
use std::ops::Deref;
use std::sync::{Arc, LazyLock};

/// The empty name, which every row that has none bears.
static EMPTY: LazyLock<Name> = LazyLock::new(|| Name(Arc::from("")));

/// A text held once, however many bear it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Name(Arc<str>);

impl Name {
    /// The text it is.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// How many bear this name, its keeper among them.
    fn bearers(&self) -> usize {
        Arc::strong_count(&self.0)
    }
}

impl Default for Name {
    /// The empty name, the one every row without a name bears.
    fn default() -> Self {
        EMPTY.clone()
    }
}

impl Deref for Name {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for Name {
    fn from(text: &str) -> Self {
        Name(Arc::from(text))
    }
}

impl From<Name> for String {
    fn from(name: Name) -> Self {
        name.0.as_ref().to_owned()
    }
}

impl PartialEq<&str> for Name {
    fn eq(&self, other: &&str) -> bool {
        &*self.0 == *other
    }
}

/// Names kept once each: the text asked for comes back as the name
/// already kept for it, where there is one.
#[derive(Debug, Default)]
pub struct Names(HashSet<Name, crate::folded::Fold>);

impl Names {
    /// `text`'s name, kept once however many ask for it.
    pub fn of(&mut self, text: &str) -> Name {
        if let Some(kept) = self.0.get(text) {
            return kept.clone();
        }
        let kept = Name::from(text);
        self.0.insert(kept.clone());
        kept
    }

    /// Whether `text` is kept.
    #[cfg(test)]
    pub(crate) fn holds(&self, text: &str) -> bool {
        self.0.contains(text)
    }

    /// Lets go of every name nothing but this bears, so a session
    /// forgotten isn't kept for a daemon's whole life.
    pub fn drop_unborne(&mut self) {
        self.0.retain(|name| name.bearers() > 1);
    }

    /// Lets go of every name.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The same text asked for twice is the one name, and another text is
    // another: pointing at one text is the whole of what a name saves.
    #[test]
    fn the_same_text_asked_for_twice_is_one_name() {
        let mut names = Names::default();
        let (one, again, other) = (names.of("opus"), names.of("opus"), names.of("haiku"));
        assert_eq!(one.as_ptr(), again.as_ptr(), "the same text was kept twice");
        assert_ne!(
            one.as_ptr(),
            other.as_ptr(),
            "two texts were kept as one name"
        );
        assert_eq!((&*one, &*other), ("opus", "haiku"), "a name isn't its text");
    }

    // A name reads as its text wherever text is read: against a `&str`,
    // as a map's key looked up by text, in order, and printed.
    #[test]
    fn a_name_reads_as_its_text() {
        let name = Name::from("delta");
        assert!(name == "delta", "a name didn't equal its own text");
        assert!(name != "proxy", "a name equalled another text");
        let kept: std::collections::HashMap<Name, u8> = [(name.clone(), 1)].into();
        assert_eq!(
            kept.get("delta"),
            Some(&1),
            "a name wasn't found by its text"
        );
        let (early, late) = (Name::from("a"), Name::from("b"));
        assert!(early < late, "names don't sort as their texts");
        assert_eq!(
            format!("{name}"),
            "delta",
            "a name didn't print as its text"
        );
        assert_eq!(String::from(name), "delta", "a name didn't give its text");
        assert_eq!(&*Name::default(), "", "the empty name holds text");
        assert_eq!(
            Name::default().as_ptr(),
            Name::default().as_ptr(),
            "the empty name was made twice"
        );
    }

    // Two keepers each hold a text both are asked for, so one text can lie
    // in two places: the two are the same name wherever names are told
    // apart, by `==`, as a set's member and as a map's key, since a bill
    // is matched to its session by the name each keeper gave.
    #[test]
    fn one_text_held_by_two_keepers_is_the_same_name() {
        let (mut hours, mut window) = (Names::default(), Names::default());
        let (one, other) = (hours.of("s1"), window.of("s1"));
        assert_ne!(
            one.as_ptr(),
            other.as_ptr(),
            "two keepers held one text between them, so this holds nothing"
        );
        assert!(one == other, "one text in two places was two names");
        let known: HashSet<Name> = [one.clone()].into();
        assert!(
            known.contains(&other),
            "a name wasn't found in a set that holds its text elsewhere"
        );
        let spent: std::collections::BTreeMap<Name, u8> = [(one, 1)].into();
        assert_eq!(
            spent.get(&other),
            Some(&1),
            "a name wasn't found by a key that holds its text elsewhere"
        );
    }

    // Only a name nothing else bears is let go: one a row still holds
    // stays, so the next row to ask for it shares it.
    #[test]
    fn only_a_name_nothing_bears_is_let_go() {
        let mut names = Names::default();
        let borne = names.of("s1");
        drop(names.of("s2"));
        names.drop_unborne();
        assert!(names.holds("s1"), "a name a row still bears was let go");
        assert!(!names.holds("s2"), "a name nothing bears was kept");
        assert_eq!(
            names.of("s1").as_ptr(),
            borne.as_ptr(),
            "a name kept was made again"
        );
        names.clear();
        assert!(!names.holds("s1"), "a cleared keeper kept a name");
    }
}
