//! What a session made of an answer of his, once the node had handed
//! it on. The node says only that it took the steer; the session may
//! still refuse it, as where its look was shown again since he read
//! it or asks more of him than to be seen, and then the look stays
//! listed. So he isn't left to wonder why, each answer goes with a
//! talk the portal names (node.rs, `saw`), and the node's record of
//! what he said under that name says whether the session took it or
//! why it didn't: the line says a refusal in the session's words, and
//! says a session is told only once its record says it took the
//! answer. Until then the line says it is being told, which is all
//! the node's own word is good for.
//!
//! A to-do's Done that its session refused is said as turned back,
//! in words of its own that the journal's line of it can be counted
//! by, and is kept for that to-do's row to say (turned.rs).

use std::collections::{HashMap, VecDeque};
use std::io::Write;

use serde_json::Value;
use terminal_kit::layout::one_line;

use super::super::Window;
use super::turned::Turn;
use crate::cells;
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
    /// Whether he picked a choice, which alone answers a question.
    pick: bool,
    /// The to-do he said is done by it, by its key, where it said
    /// that of one.
    todo: Option<String>,
    /// Whether it is a line he said (saying.rs) and no answer: its
    /// session has it once the words were taken up, and ends its
    /// turn on them whenever it does.
    line: bool,
}

/// The answers the node handed on whose sessions haven't yet said
/// what they made of them, in the order he gave them.
#[derive(Debug, Default)]
pub(in crate::window) struct Followed(VecDeque<Sent>);

impl Followed {
    /// Follows the answer that went with `talk` to the session called
    /// `by`, which says that he `did` something: a `pick` where he
    /// picked a choice, and of the to-do `todo` where it said one
    /// is done.
    pub(super) fn follows(
        &mut self,
        (talk, by): (String, String),
        did: String,
        pick: bool,
        todo: Option<String>,
    ) {
        self.keeps(Sent {
            talk,
            by,
            did,
            pick,
            todo,
            line: false,
        });
    }

    /// Follows the line of his that went with `talk` to the session
    /// called `by`, which says that he `did` say it. It is told once
    /// its session took the words up: an answer waits for its look
    /// to be lowered, and a line has nothing to wait for but a turn
    /// that may run an hour.
    pub(super) fn follows_line(&mut self, talk: String, by: String, did: String) {
        self.keeps(Sent {
            talk,
            by,
            did,
            pick: false,
            todo: None,
            line: true,
        });
    }

    /// Keeps one more followed, the oldest giving way past the most.
    fn keeps(&mut self, sent: Sent) {
        if self.0.len() == MOST {
            self.0.pop_front();
        }
        self.0.push_back(sent);
    }

    /// What the sessions made of his answers, as the node's
    /// `records` of what he said read now, in the order he gave
    /// them. Those taken and those refused are followed no more;
    /// one no record says the end of yet is.
    pub(super) fn became<'a>(
        &mut self,
        records: impl Iterator<Item = (&'a str, &'a Value)>,
    ) -> Made {
        let named: HashMap<&str, &Value> = records
            .filter_map(|(_, record)| Some((record["id"].as_str()?, record)))
            .collect();
        let mut made = Made::default();
        self.0.retain(|sent| {
            let Some(record) = named.get(sent.talk.as_str()) else {
                return true;
            };
            let Sent { by, did, .. } = sent;
            match Became::of(record) {
                Became::Sent => return true,
                Became::TakenUp if !sent.line => return true,
                Became::TakenUp | Became::Answered => {
                    let told = format!("{by} is told you {did}");
                    made.took.push((telling(by, did), told));
                    made.done.extend(sent.todo.clone());
                }
                Became::Failed => {
                    let failed = &record["failed"];
                    made.refused.push(refusal(sent, &failed["why"]));
                    if sent.pick {
                        made.back.push(by.clone());
                    }
                    made.turned.extend(sent.todo.clone().map(|key| {
                        let at = failed["at"].as_str().and_then(cells::instant);
                        let at = at.as_deref().and_then(cells::seconds);
                        let why = failed["why"].as_str().unwrap_or("").to_owned();
                        Turn { key, at, why }
                    }));
                }
            }
            false
        });
        made
    }
}

/// What sessions made of answers followed, since last read.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Made {
    /// For each answer taken, the line that said its session was
    /// being told, and the line that says it is told.
    took: Vec<(String, String)>,
    /// The line for each answer refused.
    refused: Vec<String>,
    /// What the session of each pick refused is called: what it
    /// asked is his to answer again.
    back: Vec<String>,
    /// Each to-do's Done its session turned back.
    turned: Vec<Turn>,
    /// The key of each to-do whose Done its session took.
    done: Vec<String>,
}

/// The line while the session called `by` is being told he `did`
/// something: the node has his answer, or has handed it on, and
/// nothing yet says its session took it.
pub(super) fn telling(by: &str, did: &str) -> String {
    format!("telling {by} you {did}")
}

/// The line for an answer its session refused: a session's words are
/// drawn on one line, and one that gave no reason is said without.
/// A to-do's Done is said as turned back, which no other answer is.
fn refusal(sent: &Sent, why: &Value) -> String {
    let Sent { by, did, todo, .. } = sent;
    let refused = match todo {
        Some(_) => format!("{by} turned your Done back"),
        None => format!("{by} didn't take that you {did}"),
    };
    let why = one_line(why.as_str().unwrap_or(""));
    match why.trim() {
        "" => refused,
        why => format!("{refused}: {why}"),
    }
}

impl<Out: Write> Window<Out> {
    /// Takes the node's answer to the watch of what he said: a list
    /// of it is laid again, and what a session has made since of an
    /// answer of his is said.
    pub(in crate::window) fn hears_said(&mut self, answer: &Value) {
        self.said.took(answer);
        // What a session gave back or turned back is listed so.
        self.says_what_became();
        self.found_again();
    }

    /// Says each answer of his that a session refused, over whatever
    /// the line said: the look he answered still stands. One taken
    /// is said only where the line still says its session is being
    /// told, so nothing he has come to read since gives way to it.
    pub(super) fn says_what_became(&mut self) {
        let made = self.beheld.followed.became(self.said.records());
        let Made {
            took,
            refused,
            back,
            turned,
            done,
        } = made;
        // A question whose pick was refused is his again, and a
        // to-do whose Done was is listed again, saying so.
        for by in &back {
            self.beheld.answers.gives_back(by);
        }
        // Either is what became of his Done, and untaken no more.
        for turn in turned {
            self.beheld.untaken.settled(&turn.key);
            self.beheld.turned.turns(turn);
        }
        for key in &done {
            self.beheld.untaken.settled(key);
            self.beheld.turned.took(key);
        }
        if !refused.is_empty() {
            self.modes.note = Some(refused);
            return;
        }
        for line in self.modes.note.iter_mut().flatten() {
            let taken = took.iter().find(|(telling, _)| telling == line);
            if let Some((_, told)) = taken {
                line.clone_from(told);
            }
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
        let made = followed.became(all.iter().map(|record| ("said:one", record)));
        assert!(made.took.is_empty(), "one was taken: {made:?}");
        made.refused
    }

    fn following(talks: &[&str]) -> Followed {
        let mut followed = Followed::default();
        for talk in talks {
            let by = format!("The {talk}");
            followed.follows(((*talk).to_owned(), by), "saw it".to_owned(), false, None);
        }
        followed
    }

    #[test]
    fn a_to_do_s_done_refused_is_said_as_turned_back_and_kept_with_when_and_why() {
        let key = "to-do:QEST-1:sign-in";
        let done = |followed: &mut Followed, talk: &str| {
            let went = (talk.to_owned(), "The Mirror".to_owned());
            let todo = Some(key.to_owned());
            followed.follows(went, "picked \"Done\"".to_owned(), true, todo);
        };
        let mut followed = Followed::default();
        done(&mut followed, "t-1");
        let failed = json!({"id": "t-1", "act": "answer",
            "failed": {"at": "2026-12-08T11:42:09.250Z", "why": "the key\nisn't there"}});
        let made = followed.became([("said:t-1", &failed)].into_iter());
        let line = "The Mirror turned your Done back: the key isn't there";
        assert_eq!(made.refused, [line], "said as no other answer is");
        assert_eq!(made.back, ["The Mirror"], "a pick, given back");
        let turn = Turn {
            key: key.to_owned(),
            at: Some(1_796_730_129),
            why: "the key\nisn't there".to_owned(),
        };
        assert_eq!(made.turned, [turn], "kept for its row");
        assert_eq!(made.done, [""; 0], "one refused was taken");
        // One that says no reason and no instant is kept so.
        done(&mut followed, "t-2");
        let bare = json!({"id": "t-2", "act": "answer", "failed": {"at": "noon"}});
        let made = followed.became([("said:t-2", &bare)].into_iter());
        assert_eq!(made.refused, ["The Mirror turned your Done back"]);
        let (key, at, why) = (key.to_owned(), None, String::new());
        assert_eq!(made.turned, [Turn { key, at, why }], "undated");
        // One its session took is said done, and turned back by
        // nothing; a look's pick refused names no to-do.
        done(&mut followed, "t-3");
        let went = ("t-4".to_owned(), "The Gate".to_owned());
        followed.follows(went, "picked \"Done\"".to_owned(), true, None);
        let took = json!({"id": "t-3", "act": "answer", "answered": "noon"});
        let refused = json!({"id": "t-4", "act": "answer", "failed": {"why": "no"}});
        let made = followed.became([("said:t-3", &took), ("said:t-4", &refused)].into_iter());
        assert_eq!(made.done, ["to-do:QEST-1:sign-in"], "the to-do taken");
        assert_eq!(made.turned, [], "a look's pick is a to-do's");
        let line = "The Gate didn't take that you picked \"Done\": no";
        assert_eq!(made.refused, [line], "a look's own line");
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
    fn an_answer_taken_is_said_as_told_in_its_telling_s_place_and_followed_no_more() {
        let mut followed = following(&["t-1"]);
        let answered = json!({"id": "t-1", "answered": "noon"});
        let made = followed.became([("said:one", &answered)].into_iter());
        let telling = "telling The t-1 you saw it".to_owned();
        let told = "The t-1 is told you saw it".to_owned();
        assert_eq!(made.took, [(telling, told)], "how one taken is said");
        assert_eq!(made.refused, [""; 0], "an answer taken was refused");
        // A record that came to say it failed after would be said
        // were it followed still.
        let failed = json!({"id": "t-1", "failed": {"at": "noon", "why": "late"}});
        let said = refused(&mut followed, &[failed]);
        assert_eq!(said, Vec::<String>::new(), "it was let go when taken");
    }

    #[test]
    fn a_line_of_his_is_said_as_told_once_taken_up_which_no_answer_is() {
        let mut followed = Followed::default();
        let (by, did) = ("The Gate".to_owned(), "said \"mend it\"".to_owned());
        followed.follows_line("l-1".to_owned(), by.clone(), did.clone());
        followed.follows_line("l-2".to_owned(), by, did);
        let sent = json!({"id": "l-1"});
        let made = followed.became([("said:l-1", &sent)].into_iter());
        assert_eq!(made, Made::default(), "one no session took up yet");
        let taken_up = json!({"id": "l-1", "taken_up": "noon"});
        let made = followed.became([("said:l-1", &taken_up)].into_iter());
        let telling = "telling The Gate you said \"mend it\"".to_owned();
        let told = "The Gate is told you said \"mend it\"".to_owned();
        assert_eq!(made.took, [(telling, told)], "a line taken up");
        // Let go there: the turn's own end is said by its record.
        let failed = json!({"id": "l-1", "failed": {"at": "noon", "why": "late"}});
        let said = refused(&mut followed, &[failed]);
        assert_eq!(said, Vec::<String>::new(), "it was let go when taken up");
        // One its session never took is refused in its words, and
        // gives back no question, being a pick of none.
        let failed = json!({"id": "l-2", "failed": {"at": "noon", "why": "held"}});
        let made = followed.became([("said:l-2", &failed)].into_iter());
        let line = "The Gate didn't take that you said \"mend it\": held";
        assert_eq!(made.refused, [line], "a line refused");
        assert_eq!(made.back, [""; 0], "a line gave a question back");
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
