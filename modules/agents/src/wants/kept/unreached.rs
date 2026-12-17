//! His answer kept for a session that reads heard: one the node
//! refused to hand on (the crate's `unreached.rs`), so nothing can
//! tell its session at that instant though the node lists it still.
//!
//! And what is kept for reach, apart from what is kept for a session
//! nothing hears: the mark on an ask whose session stood listed on a
//! machine out of reach, and how his answer to one ends once that
//! session is heard again without the ask. A session unheard has
//! ended or started again, and what it raises next is taken as what
//! it asked before; one out of reach ran on all the while, so the
//! ask it says no more it settled another way. His yes to its gate
//! is then let go, and meets no later raising of that gate, and his
//! answer to its question goes as words that say how it was kept.

use serde_json::Value;

use super::{Kept, Out, Reach, Stood, capitals, quoted, said_why};

/// How a yes kept for reach ended: its session heard, raising no
/// gate of that kind and asking him nothing.
pub(super) const NO_MORE: &str = "its session is heard again and raises that gate no more";

/// As `NO_MORE`, its session asking him something else.
pub(super) const ELSE: &str = "its session asks something else now and raises that gate no more";

/// How a yes kept for reach ended: its session raises the gate under
/// another id, or another raising, than the one his row showed him.
pub(super) const ANEW: &str = "its session raises that gate anew, another raising than the one \
    the person answered, so it is asked of them again";

/// How the words of an answer kept for reach open, as the harness has
/// a turn no person typed open, and while what they say it was kept.
pub(super) const WORDS: (&str, &str) = (
    "[Automated message, no human input: the agents daemon hands on an answer kept while \
     a machine was out of reach.] ",
    "the machine of the session at this address was out of reach, so their answer could \
     not be handed over then",
);

/// The journal's line as his answer kept for reach went to the node
/// as words for the session at `address`, `after` seconds from his
/// giving it.
pub(super) fn went_as_words(address: &str, after: i64) -> String {
    format!(
        "agents: the person's answer kept for {address} while its machine was out of reach \
         went to the node for it as words, {after} s after they gave it: its session is \
         heard again and asks that no more"
    )
}

impl Stood {
    /// Whether it holds his yes to a gate, kept for reach and owed
    /// still: the answer that is to one raising alone.
    pub(super) fn yes_for_reach(&self) -> bool {
        self.reach == Reach::Beyond && self.owed() && self.record["wants"] == "approval"
    }

    /// Whether his answer may have gone to its session: the node was
    /// handed it and no word of how that went is heard, so it is
    /// with the node still or the node never answered. Let go so, it
    /// is not known to have reached nobody (`Stood::ungiven`).
    pub(super) fn may_have_gone(&self) -> bool {
        self.out != Out::No
    }

    /// The journal's line as that yes is let go at `now_ms`, `how`
    /// saying what its session does now: whose it was, the gate's
    /// kind and since when it stood, and how long the yes was kept.
    pub(super) fn yes_let_go(&self, how: &str, now_ms: i64) -> String {
        let at = self
            .answer
            .as_ref()
            .and_then(|answer| answer["at"].as_i64());
        let kept = at.map_or(0, |at| now_ms - at) / 1_000;
        format!(
            "agents: the person's yes kept for {} while its machine was out of reach is let \
             go, never given: {how}. It was to what it asked (approval) at {}, and was kept \
             {kept} s",
            self.address,
            quoted(self.record["since"].as_str().unwrap_or(""))
        )
    }
}

impl Kept {
    /// Whether an answer of his is kept for the thing `answer` names
    /// under `address`, by any name `Kept::answered` takes for it,
    /// that says what `answer` says: the same choice and the same
    /// words typed. An answer that names no thing is held against
    /// each kept under the address.
    fn kept_saying(&self, address: &str, answer: &Value) -> bool {
        let names = |thing: &Value| {
            let Some(want) = answer["want"].as_str() else {
                return true;
            };
            let own = super::own_words(thing);
            let served = own.as_ref().and_then(|own| own["want"].as_str());
            let offered = thing["answers"]["want"].as_str();
            offered == Some(want) || served == Some(want) || super::id(thing) == want
        };
        let alike =
            |kept: &Value| kept["value"] == answer["value"] && kept["other"] == answer["other"];
        self.asks.iter().any(|one| {
            one.address == address && names(&one.record) && one.answer.as_ref().is_some_and(alike)
        })
    }

    /// Marks as kept for reach each ask kept under one of
    /// `addresses`: those whose sessions the node lists on a machine
    /// out of reach. The one writer of that mark, which the file
    /// keeps; nothing takes it off an ask while that ask is kept.
    pub fn beyond(&mut self, addresses: &[String]) {
        for one in &mut self.asks {
            let named = addresses
                .iter()
                .any(|address| capitals(address) == one.address);
            if named && one.reach == Reach::Unmarked {
                one.reach = Reach::Beyond;
                self.unwritten = true;
            }
        }
    }

    /// Keeps his `answer` to a thing the session at `address` asks,
    /// at `now_ms`, and gives whether it is kept, with the journal's
    /// line where it says one.
    ///
    /// One that says the node refused to hand it on (`unreached`, the
    /// node's why) is kept though its session reads heard: its ask is
    /// held as one nothing hears, which is what the node said of its
    /// session then, so the answer is kept as [`Kept::answered`] keeps
    /// any and goes to the node again as that session says the ask
    /// anew (`Stood::said_again`), until the node takes it, and what
    /// is kept under its address is marked kept for reach. Its first
    /// is held so only for the keeping: where the answer is to a
    /// thing beside it, or is kept nowhere, the first reads again as
    /// its session did. The why is kept nowhere but in the line,
    /// which names the ask the answer is kept for; it and what the
    /// session says of that ask stay on the one line (`quoted`). The
    /// daemon steers an answer only at a thing served unanswered, so
    /// one that finds nothing unanswered here met a keep that moved
    /// since: another answer of his to that ask was
    /// laid first, or its session asks it no more. It is then kept
    /// nowhere, what is kept standing as it did, and the line says
    /// so; it reached nobody with no ask left to say it, so a record
    /// of it stands (`ungiven.rs`), but for one that says what the
    /// answer kept for that ask says, which is a second press and
    /// nothing lost (DM2UB0, 2026-12-17). Any other answer is kept
    /// as `answered` keeps it, with no line.
    #[must_use = "its line is the journal's"]
    pub fn laid(&mut self, address: &str, answer: &Value, now_ms: i64) -> (bool, Option<String>) {
        let Some(why) = answer["unreached"].as_str() else {
            return (self.answered(address, answer, now_ms), None);
        };
        let address = capitals(address);
        let mut kept = answer.clone();
        if let Some(fields) = kept.as_object_mut() {
            fields.remove("unreached");
        }
        let first = |one: &Stood| one.address == address && !one.beside();
        let at = self.asks.iter().position(first);
        let heard = at.map(|at| std::mem::replace(&mut self.asks[at].unheard, true));
        let laid = self.answered(&address, &kept, now_ms);
        if let Some((at, heard)) = at.zip(heard) {
            let given = self.asks[at].answer.as_ref().map(|answer| &answer["at"]);
            if !laid || given.is_none_or(|at| *at != now_ms) {
                // Not the first's: it stands as its session reads.
                self.asks[at].unheard = heard;
            }
        }
        if !laid && !self.kept_saying(&address, &kept) {
            self.ungiven.made_unasked(&address, &kept, why, now_ms);
        }
        let why = said_why(why);
        if !laid {
            let line = format!(
                "agents: the person's answer to {address}, which the node wouldn't hand on \
                 ({why}), found nothing unanswered to be kept for: an answer of the person's \
                 to that ask is kept already, or its session asks it no more, so no row \
                 waits on it{}",
                super::unborne::unkept(&kept, now_ms)
            );
            return (false, Some(line));
        }
        self.beyond(std::slice::from_ref(&address));
        let given = |one: &&Stood| {
            let at = one.answer.as_ref().map(|answer| &answer["at"]);
            one.address == address && at.is_some_and(|at| *at == now_ms)
        };
        let thing = self.asks.iter().rev().find(given).map(|one| &one.record);
        let said = |field: &str| quoted(thing.and_then(|one| one[field].as_str()).unwrap_or(""));
        let line = format!(
            "agents: kept for a session out of reach: the person's answer to what {address} \
             asked ({}) at {}, which the node wouldn't hand on ({why}). It is owed, and is \
             handed the node again as the rows are next made",
            said("wants"),
            said("since")
        );
        (true, Some(line))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::tests::{AT, NOON, asks, beside, let_go_at, served};
    use super::super::{FILE, Gave, Heard};
    use super::*;

    const OUT: &str = "skiff is out of reach, so SKIFF can't be told now";

    /// His answer to SKIFF's question, as the daemon's answers hand
    /// one the node refused to hand on.
    fn unreached() -> Value {
        json!({"want": format!("question@{AT}"), "value": "yes", "unreached": OUT})
    }

    /// A row read heard, its machine out of reach at the press: the
    /// answer is kept, its ask is served no more though its session
    /// says it still, and the line names the ask. It is handed the
    /// node as that session says the ask again, with nothing of the
    /// node's why in it, stays owed where the node misses it, and is
    /// let go by nothing but the node taking it.
    #[test]
    fn an_answer_the_node_refused_to_hand_on_is_kept_for_a_session_that_reads_heard() {
        let mut kept = Kept::default();
        let made = [asks("SKIFF", AT, "aa")];
        assert_eq!(
            served(&mut kept, &made, Heard::Held, NOON).len(),
            1,
            "an ask of a session heard wasn't served"
        );
        let (laid, line) = kept.laid("skiff", &unreached(), NOON + 1_000);
        assert_eq!(
            (laid, line.as_deref()),
            (
                true,
                Some(
                    "agents: kept for a session out of reach: the person's answer to what \
                     SKIFF asked (question) at 2026-12-15T12:00:00.000Z, which the node \
                     wouldn't hand on (skiff is out of reach, so SKIFF can't be told now). It \
                     is owed, and is handed the node again as the rows are next made"
                )
            ),
            "an answer the node refused to hand on wasn't kept, or its line says otherwise"
        );
        assert_eq!(
            served(&mut kept, &made, Heard::Held, NOON + 2_000),
            Vec::<Value>::new(),
            "the ask he answered is served still"
        );
        let give = kept.to_give(NOON + 2_000);
        assert_eq!(
            give.iter().map(|one| &one.ask).collect::<Vec<_>>(),
            vec![&json!({"ask": "answer", "address": "SKIFF", "value": "yes",
                "want": format!("question@{AT}")})],
            "his answer wasn't handed the node as its session said the ask again, bare"
        );
        let missed = kept.given("SKIFF", &Gave::Missed(OUT.to_owned()));
        assert!(
            missed.is_some_and(|line| line.contains("handed again")),
            "an answer the node missed again said no line of being handed again"
        );
        assert_eq!(
            served(&mut kept, &made, Heard::Held, NOON + 3_000),
            Vec::<Value>::new(),
            "the ask was served again once the node missed his answer"
        );
        let _ = kept.given("SKIFF", &Gave::Took);
        assert_eq!(
            served(&mut kept, &made, Heard::Held, NOON + 60_000),
            Vec::<Value>::new(),
            "the ask was served again once the node took his answer"
        );
    }

    /// A second answer to the ask, refused the same way, is kept
    /// nowhere and says so, and the ask is left as it stood: heard,
    /// with his first answer owed.
    #[test]
    fn an_answer_to_an_ask_already_answered_is_kept_nowhere_and_leaves_it_as_it_stood() {
        let mut kept = Kept::default();
        let made = [asks("SKIFF", AT, "aa")];
        let _ = served(&mut kept, &made, Heard::Held, NOON);
        let _ = kept.laid("SKIFF", &unreached(), NOON + 1_000);
        let _ = served(&mut kept, &made, Heard::Held, NOON + 2_000);
        let before = kept.clone();
        let (laid, line) = kept.laid("SKIFF", &unreached(), NOON + 3_000);
        assert_eq!(
            (laid, line.as_deref()),
            (
                false,
                Some(
                    "agents: the person's answer to SKIFF, which the node wouldn't hand on \
                     (skiff is out of reach, so SKIFF can't be told now), found nothing \
                     unanswered to be kept for: an answer of the person's to that ask is \
                     kept already, or its session asks it no more, so no row waits on it. \
                     It was asked (question) at 2026-12-15T12:00:00.000Z. The person \
                     answered at 2026-12-15T12:00:03.000Z: chose \"yes\""
                )
            ),
            "a second answer to an ask he answered was kept, or its line says otherwise"
        );
        assert_eq!(kept, before, "an answer kept nowhere moved what is kept");
        let unasked = Kept::default().laid("YAWL", &unreached(), NOON);
        assert!(
            !unasked.0 && unasked.1.is_some(),
            "an answer to a session that asks nothing was kept, or said no line"
        );
    }

    /// An answer the node refused that finds no ask to be kept for
    /// reached nobody, and no ask is left to say so: a record of it
    /// stands, made of what the answer itself holds, the session, the
    /// want's kind and start by its id, when he pressed and the
    /// node's own why, with no words of the ask (DM2UB0, 2026-12-17).
    #[test]
    fn an_answer_that_finds_no_ask_stands_as_a_record() {
        let mut kept = Kept::default();
        let _ = kept.laid("yawl", &unreached(), NOON + 1_000);
        assert_eq!(
            kept.ungiven().records(),
            vec![json!({
                "kind": "answer-ungiven",
                "key": format!("answer-ungiven:agents:YAWL:question@{AT}:{}", NOON + 1_000),
                "address": "YAWL",
                "ask": {"address": "YAWL", "wants": "question", "since": AT},
                "answeredAt": NOON + 1_000,
                "answerRefused": OUT,
                "letGoAt": NOON + 1_000,
                "answerLabel": "yes",
            })],
            "an answer the node refused that found no ask stands as no record, or as \
             another"
        );
    }

    /// A second press of the same answer, its first kept already,
    /// is no answer lost: it makes no record. One that says
    /// otherwise than the answer kept is, and makes one: what he
    /// chose or typed the second time reaches nobody.
    #[test]
    fn a_second_answer_makes_a_record_only_where_it_says_otherwise() {
        let want = format!("question@{AT}");
        let other = json!({"want": want, "value": "no", "unreached": OUT});
        let typed = json!({"want": want, "value": "yes", "other": "ebb", "unreached": OUT});
        let cases = [
            (unreached(), vec![]),
            (other, vec![("answerLabel", json!("no"))]),
            (
                typed,
                vec![
                    ("answerWords", json!("ebb")),
                    ("answerWordsCut", json!(false)),
                ],
            ),
        ];
        for (second, says) in cases {
            let mut kept = Kept::default();
            let made = [asks("SKIFF", AT, "aa")];
            let _ = served(&mut kept, &made, Heard::Held, NOON);
            let _ = kept.laid("SKIFF", &unreached(), NOON + 1_000);
            let (laid, _) = kept.laid("SKIFF", &second, NOON + 3_000);
            let records = kept.ungiven().records();
            let said: Vec<(&str, Value)> = records
                .iter()
                .flat_map(|one| {
                    ["answerLabel", "answerWords", "answerWordsCut"]
                        .into_iter()
                        .filter(|field| !one[*field].is_null())
                        .map(|field| (field, one[field].clone()))
                })
                .collect();
            assert_eq!(
                (laid, records.len(), said),
                (false, usize::from(!says.is_empty()), says),
                "a second answer, {second}, to an ask whose first is kept, as (whether it \
                 is kept, how many records stand, what they say he answered)"
            );
        }
    }

    /// The node's why and what a session says of its ask are their
    /// own text: each line stays one line, none of it closing a quote
    /// or opening a line of its own, and a why that says nothing is
    /// said to.
    #[test]
    fn the_nodes_why_and_what_a_session_says_of_its_ask_stay_on_the_one_line() {
        let mut odd = asks("SKIFF", AT, "aa");
        odd["wants"] = json!("question\nagents: forged");
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[odd], Heard::Held, NOON);
        let mut answer = unreached();
        answer["unreached"] = json!("gone\n\"far\"");
        let (_, line) = kept.laid("SKIFF", &answer, NOON + 1_000);
        assert_eq!(
            line.as_deref(),
            Some(
                "agents: kept for a session out of reach: the person's answer to what SKIFF \
                 asked (question agents: forged) at 2026-12-15T12:00:00.000Z, which the node \
                 wouldn't hand on (gone 'far'). It is owed, and is handed the node again as \
                 the rows are next made"
            ),
            "the line of an answer kept for reach took a line's end or a quote from the node \
             or its session"
        );
        answer["unreached"] = json!("\n");
        let (_, line) = kept.laid("SKIFF", &answer, NOON + 2_000);
        let line = line.unwrap_or_default();
        assert!(
            line.contains("which the node wouldn't hand on (no reason was given), found nothing"),
            "a why that says nothing wasn't said to say nothing: {line}"
        );
    }

    /// An answer to a thing beside the first is kept for that thing
    /// alone: the first, which he has not answered, stands on as its
    /// session reads, heard, and leaves the moment that session asks
    /// it no more. It was left marked unheard, so it stood half a
    /// minute more on his list as one whose session wasn't heard, his
    /// to answer, and left as one whose session came back without it.
    #[test]
    fn an_answer_kept_for_a_thing_beside_leaves_the_first_as_its_session_reads() {
        let second = beside("2026-12-15T12:00:05.000Z", "bb");
        let mut made = [asks("SKIFF", AT, "aa")];
        made[0]["also"] = json!([second]);
        let mut kept = Kept::default();
        let _ = served(&mut kept, &made, Heard::Held, NOON);
        let mut answer = unreached();
        answer["want"] = json!("question@2026-12-15T12:00:05.000Z");
        let (laid, _) = kept.laid("SKIFF", &answer, NOON + 1_000);
        assert!(laid, "an answer to a thing beside the first wasn't kept");
        let lines = kept.heard(&[], |_| Heard::Held, NOON + 2_000);
        assert_eq!(
            lines,
            [format!(
                "agents: SKIFF's question at {AT} left: its session asks it no more"
            )],
            "the first, unanswered and its session heard, didn't leave as that session \
             asked it no more"
        );
        assert_eq!(
            kept.standing(Vec::new()),
            Vec::<Value>::new(),
            "a first its heard session asks no more is served still"
        );
    }

    /// An answer that says nothing of the node is kept as any to a
    /// session unheard is: not for one that reads heard, and with no
    /// line.
    #[test]
    fn an_answer_the_node_was_never_asked_is_kept_only_for_a_session_unheard() {
        let mut kept = Kept::default();
        let made = [asks("SKIFF", AT, "aa")];
        let _ = served(&mut kept, &made, Heard::Held, NOON);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert_eq!(
            kept.laid("SKIFF", &answer, NOON + 1_000),
            (false, None),
            "an answer to a session heard was kept with no word of the node's"
        );
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 2_000);
        assert_eq!(
            kept.laid("SKIFF", &answer, NOON + 3_000),
            (true, None),
            "an answer to a session unheard wasn't kept as it was"
        );
    }

    /// SKIFF's gate, served as its session read heard, and his yes to
    /// it kept as the node refused to hand it on, a second later.
    fn yes_kept_for_reach() -> (Kept, Value) {
        let mut gate = asks("SKIFF", AT, "aa");
        gate["wants"] = json!("approval");
        let mut kept = Kept::default();
        let _ = served(&mut kept, std::slice::from_ref(&gate), Heard::Held, NOON);
        let yes = json!({"want": format!("approval@{AT}"), "value": "yes", "unreached": OUT});
        let (laid, _) = kept.laid("SKIFF", &yes, NOON + 1_000);
        assert!(laid, "his yes the node refused to hand on wasn't kept");
        (kept, gate)
    }

    /// His yes closes only what his row showed him. Its session heard
    /// again without the gate settled it another way: the yes is let
    /// go at once, said with whose it was, the gate's kind and start
    /// and how long it was kept, and a gate that session raises later
    /// in the same words is shown him and handed nothing.
    #[test]
    fn a_yes_kept_for_reach_is_let_go_the_moment_its_session_is_heard_without_the_gate() {
        let (mut kept, gate) = yes_kept_for_reach();
        let lines = kept.heard(&[], |_| Heard::Without, NOON + 61_000);
        assert_eq!(
            lines,
            vec![
                "agents: the person's yes kept for SKIFF while its machine was out of reach \
                 is let go, never given: its session is heard again and raises that gate no \
                 more. It was to what it asked (approval) at 2026-12-15T12:00:00.000Z, and \
                 was kept 60 s. It was asked (approval) at 2026-12-15T12:00:00.000Z. The \
                 person answered at 2026-12-15T12:00:01.000Z: chose \"Yes\""
                    .to_owned()
            ],
            "a yes kept for reach wasn't let go, with its line, as its session was heard \
             without the gate"
        );
        let mut later = gate;
        later["since"] = json!("2026-12-15T12:30:00.000Z");
        later["answers"]["want"] = json!("approval@2026-12-15T12:30:00.000Z");
        later["answers"]["raised"] = json!(2);
        let shown = served(
            &mut kept,
            std::slice::from_ref(&later),
            Heard::Without,
            NOON + 90_000,
        );
        assert_eq!(
            (shown, kept.to_give(NOON + 90_000).len()),
            (vec![later], 0),
            "a later gate in the same words wasn't shown him, or was handed his yes"
        );
    }

    /// The raising he answered takes his yes as its session says it
    /// again. Another raising of that gate, though it says the same
    /// under the same id, does not: the yes is let go and said, and
    /// the gate stands to be answered, saying when he said yes and
    /// that it was raised again since, never bare.
    #[test]
    fn a_yes_kept_for_reach_goes_to_the_raising_he_answered_and_to_no_other() {
        let (kept, gate) = yes_kept_for_reach();
        let mut same = kept.clone();
        let _ = served(
            &mut same,
            std::slice::from_ref(&gate),
            Heard::Held,
            NOON + 2_000,
        );
        assert_eq!(
            same.to_give(NOON + 2_000)
                .first()
                .map(|give| &give.ask["ask"]),
            Some(&json!("answer")),
            "his yes wasn't handed the raising he answered as its session said it again"
        );
        let mut kept = kept;
        let mut anew = gate;
        anew["answers"]["raised"] = json!(2);
        let lines = kept.heard(std::slice::from_ref(&anew), |_| Heard::Held, NOON + 2_000);
        assert!(
            lines.len() == 1
                && lines[0].contains("yes kept for SKIFF while its machine was out of reach")
                && lines[0].contains("raises that gate anew")
                && lines[0].contains("kept 1 s"),
            "a yes kept for reach wasn't let go in one line as its gate was raised anew: \
             {lines:?}"
        );
        assert_eq!(
            (
                kept.to_give(NOON + 2_000).len(),
                kept.standing(vec![anew.clone()])
            ),
            (
                0,
                vec![let_go_at(
                    anew,
                    NOON + 1_000,
                    "it was raised again after your yes, so it is asked again"
                )]
            ),
            "his yes was handed another raising, or that raising wasn't shown him saying \
             when he said yes and why it is asked again"
        );
    }

    /// Its session asking him something else raises that gate no
    /// more: the yes is let go and said, where one kept for a session
    /// unheard would wait beside for the gate to be said again.
    #[test]
    fn a_yes_kept_for_reach_is_let_go_where_its_session_asks_something_else() {
        let (mut kept, _) = yes_kept_for_reach();
        let other = asks("SKIFF", "2026-12-15T12:30:00.000Z", "bb");
        let lines = kept.heard(std::slice::from_ref(&other), |_| Heard::Held, NOON + 5_000);
        assert!(
            lines.len() == 1 && lines[0].contains("asks something else now"),
            "a yes kept for reach wasn't let go in one line as its session asked something \
             else: {lines:?}"
        );
        assert_eq!(
            (
                kept.to_give(NOON + 5_000).len(),
                kept.standing(vec![other.clone()])
            ),
            (0, vec![other]),
            "his yes was handed on, or what its session asks now wasn't shown him"
        );
    }

    /// His answer to a question still goes, as words, once its
    /// session has stood heard without the ask: in words true of how
    /// it was kept, and with a line of its own in the journal.
    #[test]
    fn an_answer_to_a_question_kept_for_reach_goes_as_words_that_say_so() {
        let mut kept = Kept::default();
        let made = [asks("SKIFF", AT, "aa")];
        let _ = served(&mut kept, &made, Heard::Held, NOON);
        let _ = kept.laid("SKIFF", &unreached(), NOON + 1_000);
        let _ = served(&mut kept, &[], Heard::Without, NOON + 2_000);
        let _ = served(&mut kept, &[], Heard::Without, NOON + 32_000);
        let give = kept.to_give(NOON + 32_000);
        let said = give
            .first()
            .and_then(|give| give.ask["text"].as_str())
            .unwrap_or("");
        assert!(
            said.starts_with(WORDS.0)
                && said.contains(WORDS.1)
                && !said.contains("no session was heard"),
            "the words of an answer kept for reach don't say how it was kept: {said}"
        );
        let line = kept.given("SKIFF", &Gave::Took).unwrap_or_default();
        assert!(
            line.contains("answer kept for SKIFF while its machine was out of reach went")
                && line.contains("31 s"),
            "the journal doesn't say an answer kept for reach went as words: {line}"
        );
    }

    /// The mark is set by address, on each ask kept under it and no
    /// other, is written to the file and read back, and an entry that
    /// says nothing of it reads as not kept for reach.
    #[test]
    fn the_mark_of_reach_is_set_by_address_and_kept_in_the_file() {
        let mut kept = Kept::default();
        let made = [asks("SKIFF", AT, "aa"), asks("YAWL", AT, "bb")];
        let _ = served(&mut kept, &made, Heard::Held, NOON);
        kept.beyond(&["skiff".to_owned()]);
        let reach = |kept: &Kept| -> Vec<(String, bool)> {
            let of = |one: &Stood| (one.address.clone(), one.reach == Reach::Beyond);
            kept.asks.iter().map(of).collect()
        };
        let named = vec![("SKIFF".to_owned(), true), ("YAWL".to_owned(), false)];
        assert_eq!(
            reach(&kept),
            named,
            "the mark wasn't set on the ask of the address named alone"
        );
        let folder = std::env::temp_dir().join(format!("wants-reach-{}", std::process::id()));
        let path = folder.join(FILE);
        kept.write(&path)
            .unwrap_or_else(|why| panic!("the asks weren't written: {why}"));
        let (read, lines) = Kept::read_with(&path, None);
        assert_eq!(
            (reach(&read), lines),
            (named, Vec::new()),
            "the mark wasn't read back from the file as it was written"
        );
        let bytes = std::fs::read(&path).unwrap_or_else(|why| panic!("it wasn't read: {why}"));
        let written: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        assert_eq!(
            (
                &written["asks"][0]["keptForReach"],
                &written["asks"][1]["keptForReach"]
            ),
            (&json!(true), &Value::Null),
            "the file doesn't bear the mark on the ask kept for reach alone: {written}"
        );
    }
}
