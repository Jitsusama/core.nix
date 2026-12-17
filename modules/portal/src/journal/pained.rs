//! Which entries are pains, and how each says so. What goes wrong
//! in a window was counted only where somebody saw it and wrote it
//! down. An entry that is a pain carries two fields beside its
//! message, `OWN_PAIN` with how it went wrong and `OWN_PAIN_WORDS`
//! with words that never vary, no name or number in them, so
//! whatever follows the journal for the first counts like pains
//! together and a rewording of a message moves no count.
//!
//! Four entries are pains: a session waited for that never began
//! again, a join lost that was never made again, something the
//! portal keeps of him that couldn't be read or written, and a
//! session's record its node didn't give. The window writes the
//! first three itself, as it lives, and the program that writes a
//! record the fourth, which asks its node again for as long as its
//! page stands, so the journal can say where each came from.

/// The field that says an entry is a pain, by how it went wrong,
/// and the one that says it in words that never vary.
const PAIN: &str = "OWN_PAIN";
const WORDS: &str = "OWN_PAIN_WORDS";

/// How each pain of the portal's went wrong: something failed.
const FAILED: &str = "failed";

/// How a wait that ended with no join begins what it says of
/// itself, each with the words of its pain.
const WAITS: [(&str, &str); 2] = [
    ("didn't begin again after ", "A join didn't begin again"),
    ("wasn't made again after ", "A join wasn't made again"),
];

/// The fields of a pain said in `words`.
fn fields(words: &str) -> Vec<(&'static str, String)> {
    vec![(PAIN, FAILED.to_owned()), (WORDS, words.to_owned())]
}

/// The fields that `how` a wait stands adds to its entry: a pain's
/// where it ended with no join, and none otherwise.
pub(super) fn of_a_wait(how: &str) -> Vec<(&'static str, String)> {
    let ended = WAITS.iter().find(|(begins, _)| how.starts_with(begins));
    ended.map_or_else(Vec::new, |(_, words)| fields(words))
}

/// The fields of the pain that something the portal keeps of him
/// couldn't be read or written.
pub(super) fn of_a_failure() -> Vec<(&'static str, String)> {
    fields("Something the ostiole keeps couldn't be read or written")
}

/// The fields of the pain that a node didn't give a session's
/// record.
pub(super) fn of_a_refusal() -> Vec<(&'static str, String)> {
    fields("A session's record wasn't given by its node")
}

#[cfg(test)]
mod tests {
    use super::super::tests::{gone, listening, next};
    use crate::cells::{Cell, Standing};

    fn gate() -> Cell {
        Cell {
            address: "GATE01".to_owned(),
            name: "Gate on a Room".to_owned(),
            session: String::new(),
            standing: Standing::Quiet,
            quest: String::new(),
        }
    }

    /// The fields of a pain as an entry carries them, in `words`.
    fn pain(words: &str) -> String {
        format!("\nOWN_PAIN=failed\nOWN_PAIN_WORDS={words}\n")
    }

    #[test]
    fn a_wait_that_ended_with_no_join_is_a_pain_in_words_that_hold_no_number() {
        let (heard, journal, folder) = listening("pained-wait");
        let waits = [
            ("didn't begin again after 60 s", "A join didn't begin again"),
            ("wasn't made again after 12 s", "A join wasn't made again"),
        ];
        for (how, words) in waits {
            journal.rejoined(&gate(), how);
            let entry = next(&heard).expect("an entry for the wait's end");
            let said = format!("\nPORTAL_REJOINED={how}{}", pain(words));
            assert!(entry.ends_with(&said), "a pain after {how:?}: {entry}");
        }
        gone(&folder);
    }

    #[test]
    fn a_wait_that_stands_or_ended_joined_is_no_pain() {
        let (heard, journal, folder) = listening("pained-not");
        let stands = [
            "ended with 0: waiting 60 s for it to begin again",
            "began again after 3 s",
            "was made again after 2 s",
            "was asked for again",
            "said it didn't begin again after 3 s",
        ];
        for how in stands {
            journal.rejoined(&gate(), how);
            let entry = next(&heard).expect("an entry for the wait");
            assert!(!entry.contains("OWN_PAIN"), "a pain after {how:?}: {entry}");
        }
        gone(&folder);
    }

    #[test]
    fn what_the_portal_couldn_t_keep_of_him_is_a_pain() {
        let (heard, journal, folder) = listening("pained-kept");
        journal.failed("his marks couldn't be written: no space left");
        let entry = next(&heard).expect("an entry for what failed");
        let said = "MESSAGE=his marks couldn't be written: no space left\nPRIORITY=3\n";
        assert!(entry.starts_with(said), "what it says: {entry}");
        let pain = pain("Something the ostiole keeps couldn't be read or written");
        assert!(entry.ends_with(&pain), "{pain:?} unsaid: {entry}");
        gone(&folder);
    }
}
