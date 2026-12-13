//! What a session made of an answer of his, once the node had handed
//! it on. The node says only that it took the steer; the session may
//! still refuse it, as where its look was shown again since he read
//! it or asks more of him than to be seen, and then the look stays
//! listed. So he isn't left to wonder why, each answer goes with a
//! talk the portal names (node.rs, `saw`), and the node's record of
//! what he said under that name says whether the session took it or
//! why it didn't: the line says a refusal in the session's words, and
//! says nothing more of an answer that was taken.

use std::collections::{HashMap, VecDeque};
use std::io::Write;

use serde_json::Value;
use terminal_kit::layout::one_line;

use super::super::Window;
use crate::talks::Became;

/// How many answers are followed at once. One the node handed on and
/// no record ever speaks of, as where its session ended first, gives
/// way to the answers that come after it.
const MOST: usize = 32;

/// One answer the node handed on.
#[derive(Debug)]
struct Sent {
    /// The name of the talk it went with.
    talk: String,
    /// What the session it went to is called.
    by: String,
    /// What he did, as the line said it: that he saw it, or the
    /// choice he picked.
    did: String,
}

/// The answers the node handed on whose sessions haven't yet said
/// what they made of them, in the order he gave them.
#[derive(Debug, Default)]
pub(in crate::window) struct Followed(VecDeque<Sent>);

impl Followed {
    /// Follows the answer that went with `talk` to the session called
    /// `by`, which says that he `did` something.
    pub(super) fn follows(&mut self, talk: String, by: String, did: String) {
        if self.0.len() == MOST {
            self.0.pop_front();
        }
        self.0.push_back(Sent { talk, by, did });
    }

    /// What the line says of each answer a session refused, as the
    /// node's `records` of what he said read now, in the order he
    /// gave them. Those, and the ones taken, are followed no more;
    /// one no record says the end of yet is.
    pub(super) fn refused<'a>(
        &mut self,
        records: impl Iterator<Item = (&'a str, &'a Value)>,
    ) -> Vec<String> {
        let named: HashMap<&str, &Value> = records
            .filter_map(|(_, record)| Some((record["id"].as_str()?, record)))
            .collect();
        let mut said = Vec::new();
        self.0.retain(|sent| {
            let Some(record) = named.get(sent.talk.as_str()) else {
                return true;
            };
            match Became::of(record) {
                Became::Sent | Became::TakenUp => return true,
                Became::Answered => {}
                Became::Failed => said.push(refusal(sent, &record["failed"]["why"])),
            }
            false
        });
        said
    }
}

/// The line for an answer its session refused: a session's words are
/// drawn on one line, and one that gave no reason is said without.
fn refusal(sent: &Sent, why: &Value) -> String {
    let Sent { by, did, .. } = sent;
    let why = one_line(why.as_str().unwrap_or(""));
    match why.trim() {
        "" => format!("{by} didn't take that you {did}"),
        why => format!("{by} didn't take that you {did}: {why}"),
    }
}

impl<Out: Write> Window<Out> {
    /// Takes the node's answer to the watch of what he said: a list
    /// of it is laid again, and an answer of his that a session has
    /// refused since is said.
    pub(in crate::window) fn hears_said(&mut self, answer: &Value) {
        self.said.took(answer);
        self.found_again();
        self.says_refused();
    }

    /// Says each answer of his that a session refused, over whatever
    /// the line said: the look he answered still stands.
    pub(super) fn says_refused(&mut self) {
        let refused = self.beheld.followed.refused(self.said.records());
        if !refused.is_empty() {
            self.modes.note = Some(refused);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// What is said of the node's records of what he said, each
    /// under a key of its own as the node gives one.
    fn refused(followed: &mut Followed, all: &[Value]) -> Vec<String> {
        followed.refused(all.iter().map(|record| ("said:one", record)))
    }

    fn following(talks: &[&str]) -> Followed {
        let mut followed = Followed::default();
        for talk in talks {
            let by = format!("The {talk}");
            followed.follows((*talk).to_owned(), by, "saw it".to_owned());
        }
        followed
    }

    #[test]
    fn an_answer_a_session_refused_is_said_once_with_its_reason() {
        let mut followed = following(&["t-1"]);
        // Handed on and not yet taken up, or taken up and not ended:
        // nothing is said, and it is followed still.
        let sent = json!({"id": "t-1", "act": "answer"});
        let taken_up = json!({"id": "t-1", "act": "answer", "taken_up": "noon"});
        for record in [sent, taken_up] {
            let said = refused(&mut followed, std::slice::from_ref(&record));
            assert_eq!(said, Vec::<String>::new(), "nothing yet of {record}");
        }
        let failed = json!({"id": "t-1", "act": "answer",
            "failed": {"at": "noon", "why": "it still waits,\nas it now reads "}});
        let said = refused(&mut followed, std::slice::from_ref(&failed));
        let whole = "The t-1 didn't take that you saw it: it still waits, as it now reads";
        assert_eq!(said, [whole], "the refusal on one line");
        // Said once: the same record read again says nothing more.
        let again = refused(&mut followed, std::slice::from_ref(&failed));
        assert_eq!(again, Vec::<String>::new(), "it is said once");
    }

    #[test]
    fn a_refusal_that_gives_no_reason_is_said_without_one() {
        let mut followed = following(&["t-1"]);
        let failed = json!({"id": "t-1", "failed": {"at": "noon"}});
        let said = refused(&mut followed, &[failed]);
        assert_eq!(said, ["The t-1 didn't take that you saw it"], "no reason");
    }

    #[test]
    fn an_answer_taken_is_followed_no_more_and_nothing_is_said_of_it() {
        let mut followed = following(&["t-1"]);
        let answered = json!({"id": "t-1", "answered": "noon"});
        let said = refused(&mut followed, &[answered]);
        assert_eq!(said, Vec::<String>::new(), "an answer taken says nothing");
        // A record that came to say it failed after would be said
        // were it followed still.
        let failed = json!({"id": "t-1", "failed": {"at": "noon", "why": "late"}});
        let said = refused(&mut followed, &[failed]);
        assert_eq!(said, Vec::<String>::new(), "it was let go when taken");
    }

    #[test]
    fn only_the_talks_his_answers_went_with_are_said_in_the_order_given() {
        let mut followed = following(&["t-1", "t-2"]);
        let fails = |talk: &str| json!({"id": talk, "failed": {"at": "noon", "why": "gone"}});
        // The node lists them in an order of its own, among talks
        // that are no answer of this window's.
        let all = [fails("t-2"), fails("other"), fails("t-1")];
        let said = refused(&mut followed, &all);
        let whole = [
            "The t-1 didn't take that you saw it: gone",
            "The t-2 didn't take that you saw it: gone",
        ];
        assert_eq!(said, whole, "his own, as he gave them");
    }

    #[test]
    fn the_oldest_followed_gives_way_past_the_most_held() {
        let talks: Vec<String> = (0..=MOST).map(|nth| format!("t-{nth}")).collect();
        let talks: Vec<&str> = talks.iter().map(String::as_str).collect();
        let mut followed = following(&talks);
        let fails = |talk: &str| json!({"id": talk, "failed": {"at": "noon"}});
        let said = refused(&mut followed, &[fails("t-0"), fails("t-1")]);
        assert_eq!(
            said,
            ["The t-1 didn't take that you saw it"],
            "the first gave way"
        );
    }
}
