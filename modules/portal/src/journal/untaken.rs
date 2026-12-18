//! That a to-do is listed again in the window after he said it is
//! done, its session having neither taken that nor turned it back
//! (window/finding/untaken.rs). Its row says so where he meets it;
//! this is the entry an hour of them is counted by, one for each
//! to-do so listed again, with the seconds since his Done. A Done
//! that reached no session leaves no other record anywhere.
//!
//! And that he meets a question again after his answer, nothing
//! become of that (window/finding/asking.rs): one entry for each
//! answer, as its answers float for him again.

use super::{Journal, Weight, kept};

impl Journal {
    /// Says a to-do of the session called `by` is listed again
    /// `seconds` after he said it is done, untaken.
    pub fn untaken(&self, by: &str, seconds: i64) {
        let by = kept(by);
        let message = format!(
            "a to-do is back in the window after his Done, untaken: {by}'s, {seconds} s on"
        );
        let fields = [
            ("PORTAL_TODO_BACK", "untaken".to_owned()),
            ("PORTAL_TODO_SECONDS", seconds.to_string()),
        ];
        self.send(Weight::Odd, &message, &fields);
    }

    /// Says a question of the session called `by` has its answers
    /// before him again `seconds` after he answered it, untaken.
    pub fn answer_untaken(&self, by: &str, seconds: i64) {
        let by = kept(by);
        let back = "a question is back in the window after his answer, untaken";
        let message = format!("{back}: {by}'s, {seconds} s on");
        let fields = [
            ("PORTAL_ANSWER_BACK", "untaken".to_owned()),
            ("PORTAL_ANSWER_SECONDS", seconds.to_string()),
        ];
        self.send(Weight::Odd, &message, &fields);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{gone, listening, next};

    #[test]
    fn a_to_do_back_after_his_done_is_an_entry_that_says_whose_and_how_long_on() {
        let (heard, journal, folder) = listening("untaken");
        journal.untaken("The Mirror\nBuilds", 61);
        let entry = next(&heard).expect("an entry for the to-do back");
        let said = "MESSAGE=a to-do is back in the window after his Done, untaken: ";
        assert!(entry.starts_with(said), "what it says: {entry}");
        assert!(entry.contains("'s, 61 s on\n"), "whose, how long: {entry}");
        assert!(!entry.contains("Mirror\nBuilds"), "a name on two lines");
        let back = entry.contains("\nPORTAL_TODO_BACK=untaken\n");
        assert!(back, "what it is, as a field: {entry}");
        let seconds = entry.contains("\nPORTAL_TODO_SECONDS=61\n");
        assert!(seconds, "the seconds, as a field: {entry}");
        gone(&folder);
    }

    #[test]
    fn a_question_back_after_his_answer_is_an_entry_that_says_whose_and_how_long_on() {
        let (heard, journal, folder) = listening("answer-untaken");
        journal.answer_untaken("The Mirror\nBuilds", 75);
        let entry = next(&heard).expect("an entry for the question back");
        let said = "MESSAGE=a question is back in the window after his answer, untaken: ";
        assert!(entry.starts_with(said), "what it says: {entry}");
        assert!(entry.contains("'s, 75 s on\n"), "whose, how long: {entry}");
        assert!(!entry.contains("Mirror\nBuilds"), "a name on two lines");
        let back = entry.contains("\nPORTAL_ANSWER_BACK=untaken\n");
        assert!(back, "what it is, as a field: {entry}");
        let seconds = entry.contains("\nPORTAL_ANSWER_SECONDS=75\n");
        assert!(seconds, "the seconds, as a field: {entry}");
        gone(&folder);
    }
}
