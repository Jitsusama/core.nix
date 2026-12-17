//! What a card says for a word a hypha's record keeps. A record's
//! priority and status stay as they were written, `driving` or
//! `concluded`, because programs across the repository read them by
//! those words. The hypha tool answers a session in the mycelium's
//! words for them, `apical` and `autolysed`, and a card or a wake is
//! read beside that tool, so it says the same. `said.json` here is
//! cadence's own copy of the tool's pairs, kept in its folder since its
//! build reads no other program's.

use std::sync::LazyLock;

use serde_json::Value;

/// The tool's pairs: a record's field, then the word kept, then the
/// word said. A copy that isn't JSON pairs nothing.
static PAIRS: LazyLock<Value> = LazyLock::new(|| {
    let copy = include_str!("said.json");
    serde_json::from_str(copy).unwrap_or(Value::Null)
});

/// A hypha's priority as a card says it, and the record's own word
/// where the pairs hold none for it.
pub fn priority(kept: &str) -> &str {
    PAIRS["priority"][kept].as_str().unwrap_or(kept)
}

/// A hypha's status as a card says it, and the record's own word
/// where the pairs hold none for it.
pub fn status(kept: &str) -> &str {
    PAIRS["status"][kept].as_str().unwrap_or(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_word_is_said_by_its_pair_and_any_other_as_written() {
        assert_eq!(priority("driving"), "apical");
        assert_eq!(priority("bench"), "sclerotial");
        assert_eq!(status("concluded"), "autolysed");
        assert_eq!(status("retired"), "regressed");
        assert_eq!(status("active"), "growing");
        assert_eq!(status("paused"), "paused", "a word with no pair");
        assert_eq!(priority(""), "", "no word at all");
    }
}
