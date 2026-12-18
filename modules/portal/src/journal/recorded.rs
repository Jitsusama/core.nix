//! What the program that writes a session's record says of it to
//! the journal: that it was asked for, when its first page came
//! and of what, that one read from another machine came newest
//! first, when it was read whole, why a node gave none,
//! whether the node follows it, and that the node said what its
//! session writes before the log held it. The window's entries name the cell
//! it shows and say nothing of a record under it, so how long
//! `:Record` took to show him a page, and how long a session on
//! another machine took to come whole, could be read from his
//! screen alone and by nobody after him.
//!
//! Each entry names the session by its id, says in the field
//! `PORTAL_RECORDED` which of these it is, a word to filter by,
//! and in `PORTAL_AFTER_MS` how long after the record was asked
//! for. Each thing is said the once, however often it is found
//! to be so. A record its node didn't give is a pain (`pained`).

use std::time::Instant;

use super::{Journal, Weight, kept, pained};

/// What is said of one record, and what of it was said already.
pub struct Recorded {
    journal: Journal,
    session: String,
    asked: Instant,
    /// The words said of it that are said the once.
    once: Vec<&'static str>,
    /// Why the node last gave no record, as it was said.
    refused: Option<String>,
    followed: bool,
}

impl Recorded {
    /// Says to `journal` that the record of `session` is asked for,
    /// which is when what is said of it after is counted from.
    #[must_use]
    pub fn asked(journal: Journal, session: &str) -> Self {
        let recorded = Self {
            journal,
            session: kept(session),
            asked: Instant::now(),
            once: Vec::new(),
            refused: None,
            followed: false,
        };
        recorded.says(Weight::Said, "asked", "is asked for");
        recorded
    }

    /// Says that its first page is written, `of` what.
    pub fn page(&mut self, of: &str) {
        if self.first("page") {
            let said = format!("has its first page {}, {of}", self.after());
            self.says(Weight::Said, "page", &said);
        }
    }

    /// Says that a node gave its newest entries, the talk before
    /// them still to be read.
    pub fn newest(&mut self) {
        if self.first("newest") {
            let after = self.after();
            let said = format!("comes newest first {after}, the talk before it still to be read");
            self.says(Weight::Said, "newest", &said);
        }
    }

    /// Says that all of it is read.
    pub fn whole(&mut self) {
        if self.first("whole") {
            let said = format!("is read whole {}", self.after());
            self.says(Weight::Said, "whole", &said);
        }
    }

    /// Says `why` a node gave none, where it isn't what the node
    /// said the last time: a node asked again for as long as its
    /// page stands says the same each time.
    pub fn refused(&mut self, why: &str) {
        let why = kept(why);
        if self.refused.as_ref() != Some(&why) {
            let said = format!("isn't given by the node {}: {why}", self.after());
            // He ended nothing, and reads a page that says no.
            self.pains(Weight::Odd, "refused", &said, &pained::of_a_refusal());
            self.refused = Some(why);
        }
    }

    /// Says that the node follows it, where `follows`, and else
    /// that it does no longer, each as it comes to be so. One the
    /// node cut and was asked again at once is one still, which
    /// its talk's read says nothing of.
    pub fn follows(&mut self, follows: bool) {
        if follows == std::mem::replace(&mut self.followed, follows) {
            return;
        }
        if follows {
            let said = format!("is followed by the node {}", self.after());
            self.says(Weight::Said, "followed", &said);
        } else {
            let said = "is followed no longer, and the node asked what it gains";
            self.says(Weight::Said, "unfollowed", said);
        }
    }

    /// Says that it is read ahead of its log, the first time the
    /// node says what its session writes now, where `writes`:
    /// that a message is written no more is said of every
    /// message, and says nothing of the record.
    pub fn writes(&mut self, writes: bool) {
        if writes && self.first("ahead") {
            let said = format!("is read ahead of its log {}", self.after());
            self.says(Weight::Said, "ahead", &said);
        }
    }

    /// Whether `word` is said of it for the first time.
    fn first(&mut self, word: &'static str) -> bool {
        let first = !self.once.contains(&word);
        if first {
            self.once.push(word);
        }
        first
    }

    /// How long after it was asked for, as an entry's words say it.
    fn after(&self) -> String {
        format!("after {:.2} s", self.asked.elapsed().as_secs_f64())
    }

    fn says(&self, weight: Weight, word: &str, said: &str) {
        self.pains(weight, word, said, &[]);
    }

    /// Says `said` of it under `word`, the fields of its `pain`
    /// after its own.
    fn pains(&self, weight: Weight, word: &str, said: &str, pain: &[(&'static str, String)]) {
        let message = format!("the record of {} {said}", self.session);
        let own = [
            ("PORTAL_RECORD", self.session.clone()),
            ("PORTAL_RECORDED", word.to_owned()),
            (
                "PORTAL_AFTER_MS",
                self.asked.elapsed().as_millis().to_string(),
            ),
        ];
        self.journal
            .send(weight, &message, &[own.as_slice(), pain].concat());
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixDatagram;

    use super::*;
    use crate::journal::tests::{gone, listening, next};

    /// The next entry sent: its message as far as how long it took,
    /// what follows that, the word it is filtered by and how much
    /// it matters. Each is empty where none was sent.
    fn said(heard: &UnixDatagram) -> [String; 4] {
        let entry = next(heard).unwrap_or_default();
        let field = |name: &str| {
            let found = entry.lines().find_map(|line| line.strip_prefix(name));
            found.unwrap_or_default().to_owned()
        };
        let message = field("MESSAGE=");
        let (before, after) = message.split_once(" after ").unwrap_or((&message, ""));
        let rest = after.split_once(" s").map_or("", |(_, rest)| rest);
        let word = field("PORTAL_RECORDED=");
        [before.to_owned(), rest.to_owned(), word, field("PRIORITY=")]
    }

    /// An entry as `said` gives one, that matters as every day's
    /// do where `odd` isn't so.
    fn entry(before: &str, rest: &str, word: &str, odd: bool) -> [String; 4] {
        let weight = if odd { "4" } else { "6" };
        [before, rest, word, weight].map(str::to_owned)
    }

    /// What `said` gives where nothing was sent.
    const NONE: [String; 4] = [const { String::new() }; 4];

    #[test]
    fn each_thing_that_comes_of_a_record_is_said_once_with_its_session_and_a_word() {
        let (heard, journal, folder) = listening("recorded");
        let mut recorded = Recorded::asked(journal, "s1");
        let asked = next(&heard).expect("that it is asked for");
        assert!(
            asked.starts_with("MESSAGE=the record of s1 is asked for\nPRIORITY=6\n"),
            "what is said first: {asked:?}"
        );
        assert!(
            asked.contains("\nPORTAL_RECORD=s1\nPORTAL_RECORDED=asked\nPORTAL_AFTER_MS="),
            "its fields: {asked:?}"
        );
        recorded.page("the end of its log here");
        recorded.page("its whole log here");
        let page = entry(
            "the record of s1 has its first page",
            ", the end of its log here",
            "page",
            false,
        );
        assert_eq!(said(&heard), page, "the first page, and no second");
        recorded.newest();
        recorded.newest();
        let newest = entry(
            "the record of s1 comes newest first",
            ", the talk before it still to be read",
            "newest",
            false,
        );
        assert_eq!(said(&heard), newest, "its newest first, and no second");
        recorded.whole();
        recorded.whole();
        let whole = entry("the record of s1 is read whole", "", "whole", false);
        assert_eq!(said(&heard), whole, "that it is read, and no second");
        recorded.writes(false);
        recorded.writes(true);
        recorded.writes(true);
        let ahead = entry(
            "the record of s1 is read ahead of its log",
            "",
            "ahead",
            false,
        );
        assert_eq!(said(&heard), ahead, "what is written, once it is said");
        assert_eq!(said(&heard), NONE, "nothing said twice");
        gone(&folder);
    }

    #[test]
    fn a_node_s_refusal_is_said_as_it_changes_and_a_follow_as_it_comes_and_goes() {
        let (heard, journal, folder) = listening("recorded-refused");
        let mut recorded = Recorded::asked(journal, "s1");
        let _ = next(&heard);
        recorded.refused("no link reaches kestrel now");
        recorded.refused("no link reaches kestrel now");
        recorded.refused("kestrel\nhas no reader");
        let refused = "the record of s1 isn't given by the node";
        let odd = |why: &str| entry(refused, why, "refused", true);
        let first = odd(": no link reaches kestrel now");
        assert_eq!(said(&heard), first, "a refusal, as one he didn't end");
        let second = odd(": kestrel\\u{a}has no reader");
        assert_eq!(said(&heard), second, "another, its words kept to a line");
        // One never followed isn't said to be so no longer.
        recorded.follows(false);
        recorded.follows(true);
        recorded.follows(true);
        let followed = "the record of s1 is followed by the node";
        let followed = entry(followed, "", "followed", false);
        assert_eq!(said(&heard), followed, "a follow that stands");
        recorded.follows(false);
        recorded.follows(false);
        let gone_quiet = "the record of s1 is followed no longer, and the node asked what it gains";
        let ended = entry(gone_quiet, "", "unfollowed", false);
        assert_eq!(said(&heard), ended, "its end");
        assert_eq!(said(&heard), NONE, "nothing said twice");
        gone(&folder);
    }

    #[test]
    fn a_record_its_node_didn_t_give_is_a_pain_and_nothing_else_said_of_one_is() {
        let (heard, journal, folder) = listening("recorded-pained");
        let mut recorded = Recorded::asked(journal, "s1");
        recorded.page("what the node says of it");
        recorded.whole();
        recorded.follows(true);
        for word in ["asked", "page", "whole", "followed"] {
            let entry = next(&heard).expect("an entry for what came of it");
            assert!(!entry.contains("OWN_PAIN"), "a pain of {word}: {entry}");
        }
        recorded.refused("no link reaches kestrel now");
        let entry = next(&heard).expect("an entry for the refusal");
        let pain =
            "\nOWN_PAIN=failed\nOWN_PAIN_WORDS=A session's record wasn't given by its node\n";
        assert!(entry.ends_with(pain), "{pain:?} unsaid: {entry}");
        assert!(
            entry.contains("\nPORTAL_AFTER_MS="),
            "its own fields: {entry}"
        );
        gone(&folder);
    }
}
