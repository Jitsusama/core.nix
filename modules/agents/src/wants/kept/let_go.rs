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
//! could not be given (`answerRefused`, its kind in one word beside
//! it as `answerRefusedBy`: `let_by.rs`), the journal says it once
//! with the why quoted, and each is counted by its why, said each
//! hour one was let go. Both stay on the ask until he answers it
//! again or it ends.
//!
//! A fifth thing ends a keep the same way and is no «never given»:
//! the node took his answer and its session then turned it back
//! (`turned.rs`). Its ask stands again as these do, saying who did;
//! its line says it was given, and it is not among those counted.
//!
//! What the node says of a machine out of reach never ends a keep
//! (the crate's `unreached.rs`): such an answer is missed, and is
//! handed again `MISSED_AGAIN_MS` on, or as soon as the listing reads
//! its session in reach, for as long as that takes.

use serde_json::{Value, json};

use super::{GIVEN_AGAIN_MS, Kept, MISSED_AGAIN_MS, Out, Stood, capitals, let_words, quoted};
use crate::session::{Lives, Session};

/// Why an answer is let go where the ask under its id shows him
/// otherwise than when he answered, as its row says it to him.
pub(super) const REWORDED: &str = "what it asks changed after you answered";

/// Why a yes to a gate is let go once it is `YES_STANDS_MS` old, as
/// its row says it to him.
pub(super) const OLD_YES: &str = "your yes was more than twelve hours old, so it is asked again";

/// Why a yes kept for reach is let go where its session raises that
/// gate anew: his yes was to the raising his row showed him.
pub(super) const RAISED_ANEW: &str = "it was raised again after your yes, so it is asked again";

/// Why an answer is let go where the node took it and its session
/// then turned it back, as its row says it to him: the daemon's own
/// sentence, never the session's why, which is that session's text
/// and is served apart (`turnedBack`, `turned.rs`).
pub(super) const TURNED: &str = "its session turned the answer back";

/// Why an answer the node wouldn't hand on is kept nowhere where its
/// session raised the ask again between his press and the keeping
/// (`Kept::laid`): his answer was to the raising his row showed him.
pub(super) const ASKED_AGAIN: &str = "its session asked this again before your answer reached it";

/// What stands for a why the node left empty, so his row is never
/// blank where it says why (VV0WMB, 2026-12-17).
pub(super) const NO_REASON: &str = "no reason was given";

/// How long the node must go on refusing an answer, its session read
/// in reach all the while, before the keep ends: twice the time the
/// node gives a link before it says its machine is out of reach
/// (mycelium's `link::SILENT_AFTER`), so no refusal made while a
/// machine was going is taken as one made in reach.
const REFUSED_FOR_MS: i64 = 360_000;

/// How many such refusals at the least: one handing may meet a
/// session mid-move.
const REFUSED_TIMES: u8 = 3;

/// How long the answers let go are counted before the journal says
/// them.
const SAID_EVERY_MS: i64 = 3_600_000;

/// How many whys are counted apart in that time. The node's whys
/// name sessions and machines, so they are without number.
const WHYS_AT_MOST: usize = 8;

/// How handing his answer again stands, by what the node said of the
/// last handing and what its listing says of the ask's session. Held
/// in memory alone, so it is no part of whether two asks kept are the
/// same: a daemon started again reads every session out of reach
/// until its first listing.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Handing {
    /// Whether the listing last read every live session of its
    /// address running on one machine in reach.
    near: bool,
    /// Whether the node missed or refused the last handing, so the
    /// next waits `MISSED_AGAIN_MS`.
    missed: bool,
    /// The refusals that said nothing of reach since its session
    /// last read out of reach: when the first was handed, and how
    /// many there are.
    run: Option<(i64, u8)>,
    /// Whether the node's refusal of the last handing ended the
    /// keep, so the why his answer was let go for is the node's own
    /// sentence: known here alone, since no words tell the node's
    /// sentence from another's (`let_by.rs`).
    by_node: bool,
}

impl PartialEq for Handing {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Handing {
    /// How long the answer waits from one handing to the next.
    pub(super) fn wait(self) -> i64 {
        if self.missed {
            MISSED_AGAIN_MS
        } else {
            GIVEN_AGAIN_MS
        }
    }

    /// Takes that the node never had the last handing: its machine
    /// is out of reach, whatever the listing says yet, so no refusal
    /// before it was one made in reach.
    pub(super) fn missed(&mut self) {
        self.missed = true;
        self.run = None;
    }

    /// Takes that the node refused the handing made at `tried` and
    /// said nothing of reach, and gives whether that ends the keep:
    /// only where its session read in reach through `REFUSED_TIMES`
    /// such refusals or more, over longer than `REFUSED_FOR_MS`. A
    /// node from before it had a code for reach says `refused` for a
    /// machine it lost, and the listing learns of that after the node.
    pub(super) fn refused(&mut self, tried: i64) -> bool {
        self.missed = true;
        if !self.near {
            self.run = None;
            return false;
        }
        let (since, times) = self.run.map_or((tried, 1), |(since, times)| {
            (since, times.saturating_add(1))
        });
        self.run = Some((since, times));
        times >= REFUSED_TIMES && tried - since > REFUSED_FOR_MS
    }

    /// Takes that the answer is in the node's hands no more: taken,
    /// or let go.
    pub(super) fn settled(&mut self) {
        self.missed = false;
        self.run = None;
        self.by_node = false;
    }

    /// Takes that the node's refusal of the last handing ended the
    /// keep, until the answer is next taken or let go.
    pub(super) fn ended_by_node(&mut self) {
        self.by_node = true;
    }
}

/// The answers let go since they were last said, by why. Held in
/// memory alone, as `Handing` is.
#[derive(Clone, Debug, Default)]
pub(super) struct Gone {
    /// When the first was let go.
    since: Option<i64>,
    /// How many were let go for each why, `WHYS_AT_MOST` whys at the
    /// most.
    whys: Vec<(String, u32)>,
    /// How many were let go for a why past those.
    more: u32,
}

impl PartialEq for Gone {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Gone {
    /// Counts an answer let go for `why` at `now_ms`.
    pub(super) fn counted(&mut self, why: &str, now_ms: i64) {
        self.since.get_or_insert(now_ms);
        if let Some((_, count)) = self.whys.iter_mut().find(|(known, _)| known == why) {
            *count += 1;
        } else if self.whys.len() < WHYS_AT_MOST {
            self.whys.push((why.to_owned(), 1));
        } else {
            self.more += 1;
        }
    }

    /// The journal's line of those let go, once `SAID_EVERY_MS` have
    /// passed at `now_ms` since the first, counting anew from then:
    /// how many, and how many for each why, the most first.
    pub(super) fn said(&mut self, now_ms: i64) -> Option<String> {
        let over = now_ms - self.since?;
        if over < SAID_EVERY_MS {
            return None;
        }
        let mut was = std::mem::take(self);
        was.whys
            .sort_by(|(a, most), (b, fewer)| fewer.cmp(most).then_with(|| a.cmp(b)));
        let all: u32 = was.whys.iter().map(|(_, count)| count).sum::<u32>() + was.more;
        let mut by_why: Vec<String> = was
            .whys
            .iter()
            .map(|(why, count)| format!("{count} \"{why}\""))
            .collect();
        if was.more > 0 {
            by_why.push(format!("{} for other whys", was.more));
        }
        Some(format!(
            "agents: answers of the person's kept, then let go, never given, in {} min: \
             {all}, by why: {}",
            over / 60_000,
            by_why.join(", ")
        ))
    }
}

/// `why` as an ask says it and the journal quotes it: on one line
/// (`quoted`), and `NO_REASON` where that leaves nothing.
pub(crate) fn said_why(why: &str) -> String {
    let said = quoted(why);
    if said.is_empty() {
        return NO_REASON.to_owned();
    }
    said
}

impl Stood {
    /// Lets his answer go, never given, for `why`, and gives the
    /// journal's line of it. The ask stands again, and says from now
    /// when he answered and why that answer could not be given
    /// (`says_lost`): when is the answer's own time, else that of an
    /// answer lost before it, else `now_ms`.
    pub(super) fn let_go(&mut self, why: &str, now_ms: i64) -> String {
        let why = said_why(why);
        let answer = self.answer.take();
        self.lost_words = let_words::Words::of(answer.as_ref());
        let gave = answer.and_then(|answer| answer["at"].as_i64());
        self.lost_at = Some(gave.or(self.lost_at).unwrap_or(now_ms));
        self.taken = false;
        self.tried_at = None;
        self.out = Out::No;
        self.missed = false;
        self.handing.settled();
        let line = format!(
            "agents: the person's answer kept for {} is let go, never given, and what it \
             asks stands again saying so: \"{why}\"",
            self.address
        );
        self.lost_why = Some(why);
        line
    }

    /// Lets go his answer that the node took and its session then
    /// turned back (`turned.rs`), and gives the journal's line of it.
    /// The ask stands again as `let_go` leaves it, saying who did.
    /// The line says it was given, which `let_go`'s does not, and
    /// quotes no why: the session's is its own, counted in the line
    /// before this one.
    pub(super) fn let_go_turned(&mut self, now_ms: i64) -> String {
        let _ = self.let_go(self.turned_why(), now_ms);
        format!(
            "agents: the person's answer kept for {} is let go, turned back by its session, \
             and what it asks stands again saying so",
            self.address
        )
    }

    /// Says on `record`, the one served of this ask, when he gave an
    /// answer to it that reached no session (`answeredAt`) and, where
    /// that answer was let go and not lost with a daemon, why it could
    /// not be given (`answerRefused`), that why's kind in one word
    /// where it is known (`answerRefusedBy`; `let_by.rs`) and, where
    /// he gave it in
    /// words that stand still, those words and whether they are cut
    /// (`answerWords`, `answerWordsCut`; `let_words.rs`).
    pub(super) fn says_lost(&self, record: &mut Value) {
        let Some(at) = self.lost_at else {
            return;
        };
        record["answeredAt"] = json!(at);
        if let Some(why) = &self.lost_why {
            record["answerRefused"] = json!(why);
            let node = self.handing.by_node.then_some(super::let_by::NODE);
            if let Some(by) = super::let_by::by(why).or(node) {
                record["answerRefusedBy"] = json!(by);
            }
            if let Some(words) = &self.lost_words {
                words.say(record);
            }
        }
    }
}

/// The addresses whose every session among `live`, the node's listing
/// of those not ended, runs on one machine in reach.
#[must_use]
pub fn listed_near(live: &[Session<'_>]) -> Vec<String> {
    let mut on: Vec<(String, Option<&str>)> = Vec::new();
    for one in live {
        let near = one.lives() == Lives::Running && one.reachable();
        let machine = near.then(|| one.machine());
        for address in one.addresses().map(capitals) {
            match on.iter_mut().find(|(known, _)| *known == address) {
                Some((_, stands)) if *stands != machine => *stands = None,
                Some(_) => {}
                None => on.push((address, machine)),
            }
        }
    }
    on.into_iter()
        .filter_map(|(address, machine)| machine.map(|_| address))
        .collect()
}

impl Kept {
    /// Takes the `addresses` whose sessions the node's listing reads
    /// in reach ([`listed_near`]), for each ask kept: one read out of
    /// reach has no refusal counted against it, and an answer the
    /// node missed is handed again at the next making once its
    /// session first reads in reach.
    pub fn near(&mut self, addresses: &[String]) {
        for one in &mut self.asks {
            let near = addresses
                .iter()
                .any(|address| capitals(address) == one.address);
            let came = near && !one.handing.near;
            one.handing.near = near;
            if !near {
                one.handing.run = None;
            }
            // Only an answer whose last handing was heard of: one in
            // the node's hands is found by when it was handed.
            if came && one.handing.missed && one.owed() && one.out == Out::No {
                one.tried_at = None;
            }
        }
    }

    /// Counts each answer held `before` that an ask now says was let
    /// go, at `now_ms`: the same address, lost when the answer was
    /// given, with a why.
    pub(super) fn count_gone(&mut self, before: &[Stood], now_ms: i64) {
        let Self { asks, gone, .. } = self;
        for one in asks.iter() {
            let (Some(at), Some(why)) = (one.lost_at, &one.lost_why) else {
                continue;
            };
            let held = |was: &Stood| {
                let gave = was.answer.as_ref().and_then(|answer| answer["at"].as_i64());
                was.address == one.address && gave == Some(at)
            };
            if one.answer.is_none() && before.iter().any(held) {
                gone.counted(why, now_ms);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, answered_unheard, asks, let_go_at, served, started_again};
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
    fn back(record: Value, why: &str) -> Value {
        let_go_at(record, NOON + 2, why)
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
            lines += usize::from(kept.given("SKIFF", &Gave::Missed(OUT.to_owned())).is_some());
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
    /// another hand may write, and none without the time. The why's
    /// kind is said past a start only for a sentence that is this
    /// daemon's own: the node's words are free text, so read from the
    /// file nothing proves a sentence the node's, and one this daemon
    /// does not name may be of an ask that changed, whose words must
    /// never go by one key.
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
        let unkinded = |why: &str| {
            let mut stands = back(asked.clone(), why);
            let kind = stands
                .as_object_mut()
                .and_then(|all| all.remove("answerRefusedBy"));
            assert!(kind.is_some(), "the ask as built bore no kind to take away");
            stands
        };
        assert_eq!(
            (lines, served(&mut read, &said(), Heard::Held, NOON + 9)),
            (Vec::new(), vec![unkinded(NOBODY)]),
            "started again, the ask doesn't say when and why, a loss was said, or a \
             sentence read from the file is said to be the node's"
        );

        let mut laid = entry.clone();
        laid["lostWhy"] = json!("a line\nagents: of its own");
        let mut blank = entry.clone();
        blank["lostWhy"] = json!(" ");
        let mut other = entry.clone();
        other["lostWhy"] = json!("what it asks was changed since your answer");
        let mut own = entry.clone();
        own["lostWhy"] = json!(REWORDED);
        let mut untimed = entry;
        untimed["lostAt"] = Value::Null;
        for (entry, stands, what) in [
            (
                laid,
                unkinded("a line agents: of its own"),
                "a why laid with a line's end wasn't served on one line, or says a kind",
            ),
            (
                other,
                unkinded("what it asks was changed since your answer"),
                "a sentence this daemon doesn't name was given a kind",
            ),
            (
                own,
                back(asked.clone(), REWORDED),
                "this daemon's own sentence read from the file lost its kind",
            ),
            (
                blank,
                back(asked.clone(), NO_REASON),
                "a why laid blank was served blank",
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

    /// A why the node leaves empty is never a blank on his row: the
    /// ask says no reason was given, as the journal's line does.
    #[test]
    fn an_answer_let_go_for_no_why_says_no_reason_was_given() {
        for none in ["", " \n"] {
            let mut kept = answered_unheard("aa");
            assert!(handed(&mut kept, NOON + 3).0, "his answer wasn't handed");
            let said = kept.given("SKIFF", &Gave::Refused(none.to_owned()));
            let [asked] = self::said();
            assert_eq!(
                (said, handed(&mut kept, NOON + 3 + MINUTE).1),
                (Some(line(NO_REASON)), vec![back(asked, NO_REASON)]),
                "let go for the why {none:?}, the journal or the ask says a blank"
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
        assert_eq!(
            later,
            Vec::<String>::new(),
            "an hour with none let go said a count"
        );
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
