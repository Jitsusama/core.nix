//! A row of the person's that left with nothing let go: the journal's
//! line of it.
//!
//! An ask kept leaves with no answer of his lost four ways: the node
//! took his answer and its session read it, its session asks it no
//! more while it is heard, its session came back from being unheard
//! without it (`Kept::heard`), or its session asks something else
//! now (`Stood::said_beside`). None is a loss, so nothing at his side
//! says it, yet a row he saw is gone, and someone asked why must be
//! able to tell him from the journal which of the four it was
//! (DM2UB0, 2026-12-17).
//!
//! Two things made the line say other than what happened. A look
//! that only shows him something is served as an approval so that
//! it reaches his launcher at all, is kept as every ask is, and so
//! left as an approval, which reads as a yes of his that went: it
//! is said as a look (`kind`). And his answer to a session that is
//! heard is steered at once, the keep told nothing of it, so an ask
//! he had answered left as one its session asks no more, which
//! reads as its sender's taking back: the keep is told of each
//! steer the node took (`Kept::took`), and what he answered so
//! leaves as answered (`Steered`).
//!
//! One of the four is a pain of the daemon's own, where his answer
//! was not taken: its session came back without it. He had a row
//! on his list that went with no answer of his and no word of its
//! session's that took it back, so its line is marked for the
//! machine's count to hear (the crate's `pained.rs`).

use serde_json::{Value, json};

use super::{Kept, Reach, Stood, capitals, id, quoted, raised, same};
use crate::pained::{Marked, Pain};

/// How it left: the node took his answer and its session read it.
pub(super) const TAKEN: &str = "answered by the person and taken";

/// How it left: its session is heard and asks it no more.
pub(super) const NO_MORE: &str = "its session asks it no more";

/// How it left: its session was unheard, and is back without it.
pub(super) const BACK: &str = "its session came back without it";

/// How it left: its session asks something else in its place.
pub(super) const ELSE: &str = "its session asks something else now";

/// Every way one leaves, for the case that holds each to the words
/// a rehearsal's line says it in (apart.rs): a way added is added
/// here, and that case then asks its wording.
#[cfg(test)]
pub(super) const HOWS: [&str; 4] = [TAKEN, NO_MORE, BACK, ELSE];

impl Stood {
    /// The journal's line of it leaving for `how`: whose it was, its
    /// kind and since when it was asked, each as its session says it
    /// and on the one line (`quoted`). Nothing of what it asked or of
    /// what he answered.
    pub(super) fn left(&self, how: &str) -> String {
        format!(
            "agents: {}'s {} at {} left: {how}",
            self.address,
            quoted(kind(&self.record)),
            quoted(self.record["since"].as_str().unwrap_or(""))
        )
    }

    /// Says among `lines` that it left for `how` (`left`), and gives
    /// that it stands no more.
    pub(super) fn leaves(&self, how: &str, lines: &mut Vec<String>) -> bool {
        lines.push(self.left(how));
        false
    }

    /// As `leaves`, of one whose session, unheard until now, is
    /// heard without it, marking its line among `pains` where that
    /// is a pain (`came_back`).
    pub(super) fn leaves_back(
        &self,
        how: &str,
        lines: &mut Vec<String>,
        pains: &mut Marked,
    ) -> bool {
        let line = self.left(how);
        if let Some(pain) = self.came_back(how) {
            pains.mark(&line, pain);
        }
        lines.push(line);
        false
    }

    /// The pain it is to leave for `how`: a row of his with no
    /// answer of his, gone as its session came back without it
    /// (`BACK`), which he neither answered nor saw taken back. One
    /// kept for reach is said apart: its session ran on out of
    /// reach and may have settled it another way, which nothing
    /// here can tell from a question lost. None of one he answered
    /// (`TAKEN`), nor of one kept beside a first, which stood on no
    /// list of his.
    fn came_back(&self, how: &str) -> Option<Pain> {
        if how != BACK || self.beside() {
            return None;
        }
        Some(if self.reach == Reach::Beyond {
            Pain::CameBackInReach
        } else {
            Pain::CameBack
        })
    }
}

/// The kind a line says a `thing` kept by: a look where it only
/// shows him something (wants.rs's `shown_alone`), whatever kind it
/// is served as, and else the kind its session says.
pub(super) fn kind(thing: &Value) -> &str {
    if super::super::shown_alone(thing) {
        "look"
    } else {
        thing["wants"].as_str().unwrap_or("")
    }
}

/// His answers the node took as they were steered to a session that
/// is heard, each by its session's address and the ask it was to as
/// that then stood: its id, what it summed to and which raising it
/// was (`same`). An ask said otherwise since, or raised anew, is
/// another, which he has not answered. Held in memory alone, as
/// `let_go::Handing` is, so it is no part of whether two keeps are
/// the same: past a start nothing says which asks he answered so,
/// and one leaves as its session asking it no more.
#[derive(Clone, Debug, Default)]
pub(super) struct Steered(Vec<(String, Value)>);

impl PartialEq for Steered {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Steered {
    /// Whether the node took his answer to `one` as it stands.
    pub(super) fn holds(&self, one: &Stood) -> bool {
        let held = |(address, asked): &(String, Value)| {
            *address == one.address && same(asked, &one.record)
        };
        self.0.iter().any(held)
    }

    /// How `one` leaves: answered, where the node took his answer
    /// to it as it stands, and else as `unanswered` says.
    pub(super) fn how(&self, one: &Stood, unanswered: &'static str) -> &'static str {
        if self.holds(one) { TAKEN } else { unanswered }
    }

    /// Holds his answer to `one` no more: its session turned that
    /// answer back (turned.rs), so the ask is not one he answered
    /// and it took.
    pub(super) fn forget(&mut self, one: &Stood) {
        self.0
            .retain(|(address, asked)| *address != one.address || !same(asked, &one.record));
    }

    /// Lets go each that is to none of `asks` as it stands now, so
    /// what is held is bounded by what is kept.
    pub(super) fn kept(&mut self, asks: &[Stood]) {
        let stands = |(address, asked): &(String, Value)| {
            let alike = |one: &Stood| *address == one.address && same(asked, &one.record);
            asks.iter().any(alike)
        };
        self.0.retain(stands);
    }
}

impl Kept {
    /// Takes that the node took his answer to the thing `want` names,
    /// steered to the session heard at `address`: the ask kept of
    /// that session under that want, as it stands now, leaves as
    /// answered from here on (`Steered`). Only an ask served of
    /// itself is marked, the one a session's record is of: a thing
    /// beside it leaves with no line, and one kept beside for an
    /// answer owed has a road of its own. The `talk` that answer
    /// named, where its shell named one, is tied to the ask, so
    /// what its session says of that talk is read as said of this
    /// ask (turned.rs).
    pub fn took(&mut self, address: &str, want: &str, talk: Option<&str>) {
        let address = capitals(address);
        let named = |one: &&mut Stood| {
            let offered = one.record["answers"]["want"].as_str();
            let names = offered == Some(want) || id(&one.record) == want;
            one.address == address && !one.beside() && names
        };
        self.steered.kept(&self.asks);
        let Some(one) = self.asks.iter_mut().find(named) else {
            return;
        };
        one.turned.answered(talk);
        self.unwritten = true;
        if self.steered.holds(one) {
            return;
        }
        let said = |part: &str| one.record[part].clone();
        let asked = json!({"wants": said("wants"), "since": said("since"), "sum": said("sum"),
            "answers": {"raised": raised(&one.record)}});
        self.steered.0.push((address, asked));
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, answered_unheard, asks, served};
    use super::super::{FILE, Gave, Heard, Kept, LastWord};

    /// The journal's lines of what `kept` hears at `now_ms`, its
    /// session asking nothing and standing as `heard`.
    fn said(kept: &mut Kept, heard: Heard, now_ms: i64) -> Vec<String> {
        kept.heard(&[], |_| heard, now_ms)
    }

    #[test]
    fn an_ask_its_heard_session_asks_no_more_says_it_left_for_that() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 1),
            [format!(
                "agents: SKIFF's question at {AT} left: its session asks it no more"
            )],
            "an ask its running session dropped left with another line, or none"
        );
        assert!(
            said(&mut kept, Heard::Without, NOON + 2).is_empty(),
            "an ask that left was said to leave again"
        );
    }

    #[test]
    fn an_ask_its_session_came_back_without_says_so_as_it_leaves_and_not_before() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1_000);
        let within = [
            said(&mut kept, Heard::Without, NOON + 2_000),
            said(&mut kept, Heard::Without, NOON + 31_999),
        ];
        assert_eq!(
            within,
            [Vec::<String>::new(), Vec::new()],
            "an ask that stands its thirty seconds was said to have left"
        );
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 32_000),
            [format!(
                "agents: SKIFF's question at {AT} left: its session came back without it"
            )],
            "an ask let go once its session was back without it left with another line, or none"
        );
    }

    #[test]
    fn an_ask_whose_answer_the_node_took_says_it_left_answered() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
        let _ = kept.given("SKIFF", &Gave::Took);
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 4),
            [format!(
                "agents: SKIFF's question at {AT} left: answered by the person and taken"
            )],
            "an ask he answered, its answer taken and read, left with another line, or none"
        );
    }

    #[test]
    fn an_ask_its_session_puts_another_in_place_of_says_it_left_for_that() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        let next = [asks("SKIFF", "2026-12-15T12:05:00.000Z", "bb")];
        assert_eq!(
            kept.heard(&next, |_| Heard::Without, NOON + 1),
            [format!(
                "agents: SKIFF's question at {AT} left: its session asks something else now"
            )],
            "an ask its session put another in place of left with another line, or none"
        );
        assert!(
            kept.heard(&next, |_| Heard::Without, NOON + 2).is_empty(),
            "the ask that stands in its place was said to have left"
        );
    }

    /// One he answered, the node having taken it, left for that and
    /// not for what its session asks in its place.
    #[test]
    fn an_answered_ask_its_session_puts_another_in_place_of_says_it_left_answered() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
        let _ = kept.given("SKIFF", &Gave::Took);
        let next = [asks("SKIFF", "2026-12-15T12:05:00.000Z", "bb")];
        assert_eq!(
            kept.heard(&next, |_| Heard::Without, NOON + 4),
            [format!(
                "agents: SKIFF's question at {AT} left: answered by the person and taken"
            )],
            "an ask he answered, another asked in its place, left with another line, or none"
        );
    }

    /// What a session says of its ask is its own text: the line stays
    /// one line, and none of it closes a quote or opens another line.
    #[test]
    fn what_a_session_says_of_its_ask_stays_on_the_one_line() {
        let mut odd = asks("SKIFF", AT, "aa");
        odd["wants"] = json!("question\nagents: forged");
        odd["since"] = json!("noon\r\n\"then\"");
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[odd], Heard::Without, NOON);
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 1),
            [
                "agents: SKIFF's question agents: forged at noon  'then' left: its session asks \
              it no more"
            ],
            "the line of an ask that left took a line's end or a quote from its session"
        );
    }

    /// SKIFF's look begun at `AT`, as a session on a machine whose
    /// looks no launcher reads raises one: an approval whose one
    /// answer is that he saw it, ringing for nothing.
    fn look() -> Value {
        let mut look = asks("SKIFF", AT, "aa");
        look["wants"] = json!("approval");
        look["rings"] = json!(false);
        look["known"] = json!(format!("SKIFF approval@{AT} raised:1"));
        look["answers"] = json!({"want": format!("approval@{AT}"), "raised": 1,
            "choices": [{"value": "seen", "label": "Seen"}], "own": false});
        look
    }

    /// A look is served as an approval so that it reaches his
    /// launcher at all, and said by that kind its leaving read as a
    /// yes of his that went: three of his opens on 17 December were
    /// to be read so. One with a choice of its own asks him, and is
    /// an approval still.
    #[test]
    fn a_look_that_leaves_is_said_as_a_look_however_it_leaves() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[look()], Heard::Without, NOON);
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 1),
            [format!(
                "agents: SKIFF's look at {AT} left: its session asks it no more"
            )],
            "a look its session shows no more left as another kind, or with no line"
        );
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[look()], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let seen = json!({"want": format!("approval@{AT}"), "value": "seen"});
        assert!(
            kept.answered("SKIFF", &seen, NOON + 2),
            "his seen wasn't kept"
        );
        let _ = served(&mut kept, &[look()], Heard::Unheard, NOON + 3);
        let _ = kept.given("SKIFF", &Gave::Took);
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 4),
            [format!(
                "agents: SKIFF's look at {AT} left: answered by the person and taken"
            )],
            "a look he saw, his seen kept and taken, left as another kind, or with no line"
        );
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[look()], Heard::Without, NOON);
        kept.said_by("SKIFF", &["session:a".to_owned()]);
        let word = LastWord {
            session: "session:a".to_owned(),
            ended_ms: NOON + 5,
            still: Vec::new(),
        };
        assert_eq!(
            kept.taken_back("SKIFF", &word),
            [format!(
                "agents: let go what SKIFF asked (look) at {AT}: its session ended and took it \
                 back"
            )],
            "a look its session's last word names no more was let go as another kind"
        );
        let mut asking = look();
        asking["answers"]["choices"] = json!([{"value": "Post It"}, {"value": "seen"}]);
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asking], Heard::Without, NOON);
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 1),
            [format!(
                "agents: SKIFF's approval at {AT} left: its session asks it no more"
            )],
            "a look with a choice of its own, which asks him, left as a look"
        );
    }

    /// An answer of his to a session that is heard is steered at
    /// once, and the keep was told nothing of it: the ask then left
    /// as one its session asks no more, which reads as its sender's
    /// taking back and sent whoever counts his rows to ask a sender
    /// what ended a row he ended himself (DM2UB0, 2026-12-17).
    #[test]
    fn an_ask_he_answered_while_its_session_was_heard_says_it_left_answered() {
        let answered = |kind: &str| {
            format!("agents: SKIFF's {kind} at {AT} left: answered by the person and taken")
        };
        let question = format!("question@{AT}");
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        kept.took("skiff", &question, None);
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 1),
            [answered("question")],
            "an ask he answered, the node taking it, left as one its session took back"
        );
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[look()], Heard::Without, NOON);
        kept.took("SKIFF", &format!("approval@{AT}"), None);
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 1),
            [answered("look")],
            "a look he opened, the node taking his seen, left as one its session took back"
        );
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        kept.took("SKIFF", &question, None);
        let next = [asks("SKIFF", "2026-12-15T12:05:00.000Z", "bb")];
        assert_eq!(
            kept.heard(&next, |_| Heard::Without, NOON + 1),
            [answered("question")],
            "an ask he answered, another asked in its place, left as one put aside"
        );
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        kept.took("SKIFF", &question, None);
        let _ = said(&mut kept, Heard::Unheard, NOON + 1);
        let _ = said(&mut kept, Heard::Without, NOON + 2);
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 32_002),
            [answered("question")],
            "an ask he answered, its session back from being unheard, left as one dropped"
        );
    }

    /// The node's taking marks the one thing he answered, as its
    /// session said it then: said otherwise since, or raised anew,
    /// it is another ask, which he has not answered; and no other
    /// want, and no other session's, is marked by it.
    #[test]
    fn an_answer_taken_marks_only_the_ask_it_was_to_as_it_then_stood() {
        let dropped = [format!(
            "agents: SKIFF's question at {AT} left: its session asks it no more"
        )];
        let question = format!("question@{AT}");
        let mut raised_anew = asks("SKIFF", AT, "aa");
        raised_anew["answers"]["raised"] = json!(2);
        for (again, what) in [
            (
                asks("SKIFF", AT, "bb"),
                "an ask worded anew since he answered",
            ),
            (raised_anew, "an ask raised anew since he answered"),
        ] {
            let mut kept = Kept::default();
            let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
            kept.took("SKIFF", &question, None);
            let _ = served(&mut kept, &[again], Heard::Without, NOON + 1);
            assert_eq!(
                said(&mut kept, Heard::Without, NOON + 2),
                dropped,
                "{what} left as answered"
            );
        }
        for (address, want, what) in [
            ("SKIFF", "question@2026-12-15T12:05:00.000Z", "another want"),
            ("BUOY", question.as_str(), "another session"),
        ] {
            let mut kept = Kept::default();
            let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
            kept.took(address, want, None);
            assert_eq!(
                said(&mut kept, Heard::Without, NOON + 1),
                dropped,
                "an answer the node took to {what} marked this ask answered"
            );
        }
    }

    /// What the node took is held in memory alone: the file says
    /// nothing of it, so a daemon started since reads the ask as one
    /// its session asks no more.
    #[test]
    fn what_the_node_took_is_no_part_of_the_file() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        let folder = std::env::temp_dir().join(format!("wants-took-{}", std::process::id()));
        let path = folder.join(FILE);
        kept.write(&path).expect("the asks written");
        let before = std::fs::read(&path).expect("the file read");
        kept.took("SKIFF", &format!("question@{AT}"), None);
        let _ = served(
            &mut kept,
            &[asks("SKIFF", AT, "aa")],
            Heard::Without,
            NOON + 1,
        );
        kept.write(&path).expect("the asks written again");
        let after = std::fs::read(&path).expect("the file read again");
        let (mut read, _) = Kept::read(&path);
        let _ = std::fs::remove_dir_all(&folder);
        assert_eq!(
            String::from_utf8_lossy(&after),
            String::from_utf8_lossy(&before),
            "what the node took of his answer was written to the file"
        );
        assert_eq!(
            said(&mut read, Heard::Without, NOON + 2),
            [format!(
                "agents: SKIFF's question at {AT} left: its session asks it no more"
            )],
            "a daemon started since read an ask as answered that no file says was"
        );
    }
}
