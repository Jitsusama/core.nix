//! The keys of a record that were said and that this build read as
//! none said, or without a part it couldn't read: noted by each
//! key's reader as the record is read, and taken by whatever reads
//! the record whole, which alone may know whose it is.

use std::cell::RefCell;

use serde::de::DeserializeOwned;
use serde_json::Value;

thread_local! {
    /// The keys noted on this thread since they were last taken: a
    /// record is read in one go on one thread, so those noted
    /// between two takings are one record's.
    static NOTED: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

/// Notes that what was said under `key` was read as none said, or
/// without a part of it. A key is this build's own word and never
/// another machine's, and each is noted once, so no more are held
/// than a record has keys.
pub(crate) fn note(key: &'static str) {
    NOTED.with_borrow_mut(|noted| {
        if !noted.contains(&key) {
            noted.push(key);
        }
    });
}

/// Notes `key` where `word`, read as none said under it, says
/// something: a word that is null says nothing, and one past
/// reading was noted as it was read ([`word`]).
pub(crate) fn lost(key: &'static str, word: &Value) {
    if !word.is_null() {
        note(key);
    }
}

/// What `word` reads as where the shape its key keeps takes it:
/// none where it says nothing, and none, noted under `key`, where
/// it says what that shape doesn't take.
pub(crate) fn read<T: DeserializeOwned>(key: &'static str, word: Value) -> Option<T> {
    if word.is_null() {
        return None;
    }
    let read = serde_json::from_value(word).ok();
    if read.is_none() {
        note(key);
    }
    read
}

/// [`read`], of a word that is a map alone: a shape with named
/// parts would be read off a list too, each part by its place, and
/// no node says one so.
pub(crate) fn mapped<T: DeserializeOwned>(key: &'static str, word: Value) -> Option<T> {
    if word.is_object() {
        return read(key, word);
    }
    lost(key, &word);
    None
}

/// The keys noted on this thread since the last taking, in the
/// order they were noted, and none left behind.
pub(crate) fn taken() -> Vec<&'static str> {
    NOTED.take()
}

/// The word `said` hands under `key`, as [`super::word`] reads it,
/// noted where it was written and couldn't be read at all: it reads
/// as null, which a word that says nothing does too, and only here
/// are the two told apart.
pub(crate) fn word<'de, D: serde::Deserializer<'de>>(
    key: &'static str,
    said: D,
) -> Result<Value, D::Error> {
    let (word, past) = super::word_or_past(said)?;
    if past {
        note(key);
    }
    Ok(word)
}
