//! What the program that writes a session's record says of it to
//! the journal: that it was asked for, when its first page came
//! and of what, whether one read from another machine came newest
//! first, when it was read whole, why a node gave none, and
//! whether the node follows it. The window's entries name the cell
//! it shows and say nothing of a record under it, so how long
//! `:Record` took to show him a page, and whether a session on
//! another machine came from its newest or whole from its first
//! entry, could be read from his screen alone and by nobody after
//! him.
//!
//! Each entry names the session by its id, says in the field
//! `PORTAL_RECORDED` which of these it is, a word to filter by,
//! and in `PORTAL_AFTER_MS` how long after the record was asked
//! for. Each thing is said the once, however often it is found
//! to be so.

use std::time::Instant;

use super::{Journal, Weight, kept};

/// What is said of one record, and what of it was said already.
pub struct Recorded {
    journal: Journal,
    session: String,
    asked: Instant,
    paged: bool,
    whole: bool,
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
            paged: false,
            whole: false,
            refused: None,
            followed: false,
        };
        recorded.says(Weight::Said, "asked", "is asked for");
        recorded
    }

    /// Says that its first page is written, `of` what.
    pub fn page(&mut self, of: &str) {
        if !std::mem::replace(&mut self.paged, true) {
            let said = format!("has its first page {}, {of}", self.after());
            self.says(Weight::Said, "page", &said);
        }
    }

    /// Says that a node gave its newest entries, the talk before
    /// them still to be read.
    pub fn newest(&self) {
        let after = self.after();
        let said = format!("comes newest first {after}, the talk before it still to be read");
        self.says(Weight::Said, "newest", &said);
    }

    /// Says that all of it is read, and `how` where that isn't as
    /// a record is read every day.
    pub fn whole(&mut self, how: &str) {
        if !std::mem::replace(&mut self.whole, true) {
            let said = format!("is read whole {}{how}", self.after());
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
            self.says(Weight::Odd, "refused", &said);
            self.refused = Some(why);
        }
    }

    /// Says that the node follows it, once a follow `stands`, and
    /// that it does no longer once none is even `asked` for. One
    /// the node cut and was asked again at once is one still.
    pub fn follows(&mut self, stands: bool, asked: bool) {
        if stands && !self.followed {
            let said = format!("is followed by the node {}", self.after());
            self.says(Weight::Said, "followed", &said);
            self.followed = true;
        } else if !asked && self.followed {
            let said = "is followed no longer, and the node asked what it gains";
            self.says(Weight::Said, "unfollowed", said);
            self.followed = false;
        }
    }

    /// How long after it was asked for, as an entry's words say it.
    fn after(&self) -> String {
        format!("after {:.2} s", self.asked.elapsed().as_secs_f64())
    }

    fn says(&self, weight: Weight, word: &str, said: &str) {
        let message = format!("the record of {} {said}", self.session);
        let fields = [
            ("PORTAL_RECORD", self.session.clone()),
            ("PORTAL_RECORDED", word.to_owned()),
            (
                "PORTAL_AFTER_MS",
                self.asked.elapsed().as_millis().to_string(),
            ),
        ];
        self.journal.send(weight, &message, &fields);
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
        let newest = entry(
            "the record of s1 comes newest first",
            ", the talk before it still to be read",
            "newest",
            false,
        );
        assert_eq!(said(&heard), newest, "that it came from its newest");
        recorded.whole("");
        recorded.whole(", from its first entry");
        let whole = entry("the record of s1 is read whole", "", "whole", false);
        assert_eq!(said(&heard), whole, "that it is read, and no second");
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
        // Asked for and not yet standing, it is no follow yet.
        recorded.follows(false, true);
        recorded.follows(true, true);
        recorded.follows(true, true);
        let followed = "the record of s1 is followed by the node";
        let followed = entry(followed, "", "followed", false);
        assert_eq!(said(&heard), followed, "a follow that stands");
        // One the node cut, asked again at once, is one still.
        recorded.follows(false, true);
        assert_eq!(said(&heard), NONE, "a follow asked again");
        recorded.follows(false, false);
        recorded.follows(false, false);
        let gone_quiet = "the record of s1 is followed no longer, and the node asked what it gains";
        let ended = entry(gone_quiet, "", "unfollowed", false);
        assert_eq!(said(&heard), ended, "its end");
        assert_eq!(said(&heard), NONE, "nothing said twice");
        gone(&folder);
    }
}
