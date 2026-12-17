//! His answer kept, then let go, never given: what the ask it was to
//! says of that once it stands again, and when the node's refusals
//! end a keep.
//!
//! An answer kept is owed its session until the node takes it. Four
//! things end that with the ask still standing: the node refuses it
//! for good, the ask under its id says otherwise than when he
//! answered, his yes to a gate is half a day old, or the node goes on
//! refusing it though its session stands in reach. He believes he
//! answered, so none of them is silent at his side: the ask stands
//! again saying when he answered (`answeredAt`) and why that answer
//! could not be given (`answerRefused`), the journal says it once
//! with the why quoted, and each is counted by its why, said each
//! hour one was let go.

use super::Kept;

/// Why an answer is let go where the ask under its id shows him
/// otherwise than when he answered, as its row says it to him.
pub(super) const REWORDED: &str = "what it asks changed after you answered";

/// Why a yes to a gate is let go once it is `YES_STANDS_MS` old, as
/// its row says it to him.
pub(super) const OLD_YES: &str = "your yes was more than twelve hours old, so it is asked again";

impl Kept {
    /// Takes the `addresses` whose every live session the node's
    /// listing reads running on one machine in reach.
    pub fn near(&mut self, addresses: &[String]) {
        let _ = (&self.asks, addresses);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, answered_unheard, asks, served, started_again};
    use super::super::{Gave, Heard, MISSED_AGAIN_MS, YES_STANDS_MS};
    use super::*;

    const OUT: &str = "skiff is out of reach, so SKIFF can't be told now";
    const NOBODY: &str = "no session goes by SKIFF";
    const MINUTE: i64 = 60_000;

    /// SKIFF's ask as its session says it again.
    fn said() -> [Value; 1] {
        [asks("SKIFF", AT, "aa")]
    }

    /// Whether his answer was handed the node as SKIFF's session said
    /// its ask again at `now_ms`, with what is served of it then.
    fn handed(kept: &mut Kept, now_ms: i64) -> (bool, Vec<Value>) {
        let shown = served(kept, &said(), Heard::Held, now_ms);
        (!kept.to_give(now_ms).is_empty(), shown)
    }

    /// SKIFF's ask as it stands again once his answer of two past
    /// noon was let go for `why`.
    fn back(mut record: Value, why: &str) -> Value {
        record["answeredAt"] = json!(NOON + 2);
        record["answerRefused"] = json!(why);
        record
    }

    /// The journal's line of an answer kept for SKIFF let go for
    /// `why`.
    fn line(why: &str) -> String {
        format!(
            "agents: the person's answer kept for SKIFF is let go, never given, and what it \
             asks stands again saying so: \"{why}\""
        )
    }

    /// A machine out of reach for a day is no reason to drop what he
    /// answered: handed a hundred times and missed each, his answer
    /// is owed still, its ask stays off his list and the journal says
    /// the miss once.
    #[test]
    fn an_answer_the_node_cant_hand_on_for_reach_is_kept_however_often_it_is_missed() {
        let mut kept = answered_unheard("aa");
        let mut lines = 0;
        for round in 0..100 {
            let at = NOON + 3 + round * MISSED_AGAIN_MS;
            assert_eq!(
                handed(&mut kept, at),
                (true, Vec::new()),
                "round {round}: his answer wasn't handed again, or its ask was served"
            );
            lines += usize::from(
                kept.given("SKIFF", &Gave::Missed(OUT.to_owned()))
                    .is_some(),
            );
        }
        assert_eq!(lines, 1, "a miss was said {lines} times");
    }

    /// A missed answer is handed again a minute on, and not at every
    /// making of the rows five seconds apart; and at once when the
    /// listing first reads its session in reach.
    #[test]
    fn a_missed_answer_is_handed_again_a_minute_on_or_once_its_session_reads_in_reach() {
        let mut kept = answered_unheard("aa");
        let first = NOON + 3;
        assert!(handed(&mut kept, first).0, "his answer wasn't handed");
        let _ = kept.given("SKIFF", &Gave::Missed(OUT.to_owned()));
        assert!(
            !handed(&mut kept, first + MISSED_AGAIN_MS - 1).0,
            "an answer the node missed was handed again inside the minute"
        );
        assert!(
            handed(&mut kept, first + MISSED_AGAIN_MS).0,
            "an answer the node missed wasn't handed again a minute on"
        );
        let _ = kept.given("SKIFF", &Gave::Missed(OUT.to_owned()));
        kept.near(&["skiff".to_owned()]);
        let soon = first + MISSED_AGAIN_MS + 1_000;
        assert!(
            handed(&mut kept, soon).0,
            "its session read in reach, a missed answer waited out its minute"
        );
        let _ = kept.given("SKIFF", &Gave::Missed(OUT.to_owned()));
        kept.near(&["skiff".to_owned()]);
        assert!(
            !handed(&mut kept, soon + 5_000).0,
            "in reach all the while, a missed answer was handed again inside the minute"
        );
    }

    /// What the node will never take ends the keep at once: the ask
    /// stands again saying when he answered and why his answer could
    /// not be given, nothing is handed any more, and the journal
    /// says it with the why quoted.
    #[test]
    fn an_answer_the_node_refuses_for_good_puts_its_ask_back_saying_when_and_why() {
        let mut kept = answered_unheard("aa");
        assert!(handed(&mut kept, NOON + 3).0, "his answer wasn't handed");
        let why = "a steer names\n its \"act\"";
        let said = kept.given("SKIFF", &Gave::Refused(why.to_owned()));
        assert_eq!(
            said,
            Some(line("a steer names  its 'act'")),
            "the journal's line of an answer refused for good says otherwise"
        );
        let [asked] = self::said();
        assert_eq!(
            handed(&mut kept, NOON + 3 + MINUTE),
            (false, vec![back(asked, "a steer names  its 'act'")]),
            "the ask didn't stand again saying when he answered and why it wasn't given, \
             or his answer was handed on"
        );
    }

    /// A refusal that says nothing of reach ends the keep only where
    /// the listing read its session in reach on one machine all the
    /// while, across three refusals or more and longer than six
    /// minutes: a node from before it said `unreached` says `refused`
    /// for a machine it lost, and the listing lags the node.
    #[test]
    fn a_refusal_that_says_nothing_of_reach_ends_the_keep_only_in_reach_for_six_minutes() {
        let refused = Gave::Unhanded(NOBODY.to_owned());
        let near = ["SKIFF".to_owned()];
        let [asked] = said();

        // Never read in reach: owed for good, whatever the count.
        let mut far = answered_unheard("aa");
        for round in 0..30 {
            let at = NOON + 3 + round * MINUTE;
            assert_eq!(
                handed(&mut far, at),
                (true, Vec::new()),
                "round {round}: out of reach, a refused answer wasn't kept and handed again"
            );
            let _ = far.given("SKIFF", &refused);
        }

        // In reach all the while: let go by the first refusal more
        // than six minutes past the first, and no sooner.
        let mut kept = answered_unheard("aa");
        for round in 0..=6 {
            kept.near(&near);
            let at = NOON + 3 + round * MINUTE;
            assert_eq!(
                handed(&mut kept, at),
                (true, Vec::new()),
                "round {round}: a refused answer was let go inside its six minutes"
            );
            let _ = kept.given("SKIFF", &refused);
        }
        kept.near(&near);
        let at = NOON + 3 + 7 * MINUTE;
        assert!(handed(&mut kept, at).0, "it wasn't handed a last time");
        assert_eq!(
            kept.given("SKIFF", &refused),
            Some(line(NOBODY)),
            "refused in reach past six minutes, the keep didn't end with its line"
        );
        assert_eq!(
            handed(&mut kept, at + MINUTE),
            (false, vec![back(asked, NOBODY)]),
            "the ask didn't stand again saying when he answered and the node's why"
        );

        // One listing that reads it out of reach, or a miss the node
        // says is for reach, starts the six minutes anew.
        for breaks in ["a listing out of reach", "a miss for reach"] {
            let mut kept = answered_unheard("aa");
            for round in 0..=12 {
                if round != 5 || breaks != "a listing out of reach" {
                    kept.near(&near);
                } else {
                    kept.near(&[]);
                }
                let at = NOON + 3 + round * MINUTE;
                assert_eq!(
                    handed(&mut kept, at),
                    (true, Vec::new()),
                    "{breaks}, round {round}: the keep ended inside six minutes unbroken"
                );
                let missed = round == 5 && breaks == "a miss for reach";
                let gave = if missed {
                    Gave::Missed(OUT.to_owned())
                } else {
                    refused.clone()
                };
                let _ = kept.given("SKIFF", &gave);
            }
        }
    }

    /// The ask under its id says otherwise than when he answered: his
    /// answer is to what he saw and is never handed, and the ask as
    /// it stands now says when he answered and that it changed.
    #[test]
    fn an_answer_to_an_ask_worded_anew_puts_it_back_saying_it_changed() {
        let mut kept = answered_unheard("aa");
        let other = [asks("SKIFF", AT, "bb")];
        let lines = kept.heard(&other, |_| Heard::Unheard, NOON + 3);
        assert_eq!(
            lines,
            vec![line(REWORDED)],
            "the journal's lines of an answer let go as its ask changed say otherwise"
        );
        let [asked] = other.clone();
        assert_eq!(
            (kept.to_give(NOON + 3).len(), kept.standing(other.to_vec())),
            (0, vec![back(asked, REWORDED)]),
            "the ask worded anew was handed his answer, or stands again bare"
        );
    }

    /// The mark an answer lost with a daemon leaves isn't taken off
    /// by its ask saying otherwise: the ask stands saying when he
    /// answered and that it changed since, never bare.
    #[test]
    fn a_mark_of_an_answer_lost_with_a_daemon_stays_where_its_ask_is_worded_anew() {
        let mut kept = answered_unheard("aa");
        let (mut read, ..) = started_again(&mut kept, "wants-lost-reworded");
        let other = [asks("SKIFF", AT, "bb")];
        let lines = read.heard(&other, |_| Heard::Unheard, NOON + 9);
        let [asked] = other.clone();
        assert_eq!(
            (lines, read.standing(other.to_vec())),
            (Vec::new(), vec![back(asked, REWORDED)]),
            "an ask whose answer was lost with a daemon stands bare once it says \
             otherwise, or a line said an answer was let go that no daemon held"
        );
    }

    /// A yes half a day old is handed no gate: the gate its session
    /// says again stands on his list saying when he said yes and that
    /// it is asked again for its age.
    #[test]
    fn a_yes_twelve_hours_old_puts_its_gate_back_saying_so() {
        let mut kept = Kept::default();
        let mut gate = asks("SKIFF", AT, "aa");
        gate["wants"] = json!("approval");
        let _ = served(&mut kept, &[gate.clone()], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let yes = json!({"want": format!("approval@{AT}"), "value": "yes"});
        assert!(
            kept.answered("SKIFF", &yes, NOON + 2),
            "the yes wasn't kept"
        );
        let late = NOON + 2 + YES_STANDS_MS;
        let lines = kept.heard(std::slice::from_ref(&gate), |_| Heard::Unheard, late);
        assert_eq!(
            lines,
            vec![line(OLD_YES)],
            "the journal's lines of a yes let go for its age say otherwise"
        );
        assert_eq!(
            (kept.to_give(late).len(), kept.standing(vec![gate.clone()])),
            (0, vec![back(gate, OLD_YES)]),
            "a yes twelve hours old was handed its gate, or the gate stands again bare"
        );
    }

    /// Why an answer was let go is kept in the file beside when he
    /// gave it, so the ask says both past a start of the daemon, which
    /// says no loss of it; one line of it, since the file is one
    /// another hand may write, and none without the time.
    #[test]
    fn why_an_answer_was_let_go_is_read_back_from_the_file_on_one_line() {
        let mut kept = answered_unheard("aa");
        assert!(handed(&mut kept, NOON + 3).0, "his answer wasn't handed");
        let _ = kept.given("SKIFF", &Gave::Refused(NOBODY.to_owned()));
        let (mut read, lines, entry) = started_again(&mut kept, "wants-let-go");
        assert_eq!(
            (&entry["answeredAt"], &entry["lostAt"], &entry["lostWhy"]),
            (&Value::Null, &json!(NOON + 2), &json!(NOBODY)),
            "the file doesn't say when he answered and why it was let go: {entry}"
        );
        let [asked] = said();
        assert_eq!(
            (lines, served(&mut read, &said(), Heard::Held, NOON + 9)),
            (Vec::new(), vec![back(asked.clone(), NOBODY)]),
            "started again, the ask doesn't say when and why, or a loss was said"
        );

        let mut laid = entry.clone();
        laid["lostWhy"] = json!("a line\nagents: of its own");
        let mut untimed = entry;
        untimed["lostAt"] = Value::Null;
        for (entry, stands, what) in [
            (
                laid,
                back(asked.clone(), "a line agents: of its own"),
                "a why laid with a line's end wasn't served on one line",
            ),
            (untimed, asked, "a why with no time was served"),
        ] {
            let folder = std::env::temp_dir().join(format!("wants-why-{}", std::process::id()));
            let path = folder.join(super::super::FILE);
            std::fs::create_dir_all(&folder).unwrap_or_else(|why| panic!("no folder: {why}"));
            std::fs::write(&path, json!({"v": 1, "asks": [entry]}).to_string())
                .unwrap_or_else(|why| panic!("the file wasn't written: {why}"));
            let (mut read, _) = Kept::read(&path);
            let _ = std::fs::remove_dir_all(&folder);
            assert_eq!(
                served(&mut read, &said(), Heard::Held, NOON + 9),
                vec![stands],
                "{what}"
            );
        }
    }

    /// Each answer let go is counted by its why, and the journal says
    /// the count once an hour has passed since the first, then counts
    /// anew; an hour with none says nothing.
    #[test]
    fn the_answers_let_go_are_counted_by_why_and_said_each_hour() {
        let mut kept = Kept::default();
        let asked = [asks("SKIFF", AT, "aa"), asks("YAWL", AT, "aa")];
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        let mut at = NOON;
        for sum in ["bb", "cc"] {
            let _ = kept.heard(&asked, |_| Heard::Unheard, at);
            let _ = kept.heard(&[], |_| Heard::Unheard, at + 1);
            for address in ["SKIFF", "YAWL"] {
                assert!(
                    kept.answered(address, &answer, at + 2),
                    "{address}'s answer wasn't kept"
                );
            }
            // SKIFF's ask says otherwise; YAWL's is said again and
            // the node refuses his answer to it for good.
            let anew = [asks("SKIFF", AT, sum), asks("YAWL", AT, "aa")];
            let _ = kept.heard(&anew, |_| Heard::Unheard, at + 3);
            let _ = kept.given("YAWL", &Gave::Refused(NOBODY.to_owned()));
            let _ = kept.heard(&[], |_| Heard::Unheard, at + 4);
            at += MINUTE;
        }
        let hour = 60 * MINUTE;
        let before = kept.heard(&[], |_| Heard::Unheard, NOON + 3 + hour - 1);
        assert_eq!(before, Vec::<String>::new(), "counted before its hour");
        let after = kept.heard(&[], |_| Heard::Unheard, NOON + 3 + hour);
        assert_eq!(
            after,
            vec![format!(
                "agents: answers of the person's kept, then let go, never given, in 60 min: \
                 4, by why: 2 \"{NOBODY}\", 2 \"{REWORDED}\""
            )],
            "the hour's count of answers let go says otherwise"
        );
        let later = kept.heard(&[], |_| Heard::Unheard, NOON + 3 + 3 * hour);
        assert_eq!(later, Vec::<String>::new(), "an hour with none let go said a count");
    }

    /// His answer handed as words to a session that asks it no more
    /// is kept, however often the node misses it: a miss is for reach
    /// or a node not there, and neither lets words of his go.
    #[test]
    fn words_the_node_misses_are_handed_again_without_end() {
        let mut asked = asks("SKIFF", AT, "aa");
        asked["asked"] = json!("Ship the fix?");
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asked], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(kept.answered("SKIFF", &answer, NOON + 2), "not kept");
        let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
        for round in 0..20 {
            let at = NOON + 31_000 + round * MINUTE;
            let lines = kept.heard(&[], |_| Heard::Without, at);
            assert_eq!(
                (lines, kept.to_give(at).len()),
                (Vec::new(), 1),
                "round {round}: words the node missed were let go, or not handed again"
            );
            let _ = kept.given("SKIFF", &Gave::Missed(OUT.to_owned()));
        }
    }
}
