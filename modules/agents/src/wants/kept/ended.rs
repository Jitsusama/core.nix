//! His answer kept for a session that ended: when the keep ends.
//!
//! An answer is kept in silence only for a session that may yet take
//! it: one on a machine out of reach, parked, or being carried. One
//! the node's listing says chose its end, or names nowhere though
//! its machine is in reach, takes nothing, and before this its
//! answer was kept without end, off his list, he believing it given
//! (DM2UB0, 2026-12-17). Such an answer is let go once the listing
//! has read so for `ENDED_FOR_MS` without a break. Nobody is left to
//! ask what it answered, so the thing he answered goes with it, and
//! a record of the answer stands in its place saying when he
//! answered and why (`ungiven.rs`): an ask standing again would ask
//! him anew for a session nobody will hear from (DM2UB0,
//! 2026-12-17). What that session asked beside it, which he never
//! answered, stands on as an ask, as any ask of an ended session
//! does. The record is written before the ask goes; where it can't
//! be, the ask stands again saying so, as any answer let go does
//! (`let_go.rs`), so his answer never goes with nothing to say it.
//!
//! An end not chosen is a session carried, signalled or beginning
//! again, which says it will be back: it is not read as ended while
//! the node lists it, and is as one named nowhere once the node
//! lists it no more. An address named nowhere is ended only where
//! the machines its sessions were last listed on are each listed in
//! reach: with one of them out of reach or unlisted, that is a
//! matter of reach, and reach never ends a keep.

use std::collections::HashMap;

use serde_json::Value;

use super::{Kept, LastWord, Stood, next_first, same};

/// Why an answer is let go where its session ended, as its row says
/// it to him.
pub(super) const ENDED: &str = "its session ended";

/// How long an address must read as ended before its answers are let
/// go: as long as a refusal that says nothing of reach must stand
/// (`let_go::REFUSED_FOR_MS`), so a node or a machine starting again,
/// which lists nothing for seconds, never meets it.
const ENDED_FOR_MS: i64 = 360_000;

/// What one record of the node's listing says of a session's end.
#[derive(Clone, Debug)]
pub struct Listed {
    /// An address the session goes by, in capitals.
    pub address: String,
    /// The machine it is on, as the node names it.
    pub machine: String,
    /// Whether it says it ended, an end it chose.
    pub chose_end: bool,
    /// Whether its machine is in reach.
    pub near: bool,
}

/// What was read of one address: the machines its sessions were last
/// listed on, and since when it reads as ended without a break.
#[derive(Clone, Debug, Default)]
struct Read {
    machines: Vec<String>,
    since: Option<i64>,
}

/// What was read of each address an ask is kept under. Held in
/// memory alone, as `let_go::Handing` is: a daemon started again
/// reads anew, and knows no machine of an address named nowhere.
#[derive(Clone, Debug, Default)]
pub(super) struct Reading(HashMap<String, Read>);

impl PartialEq for Reading {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Reading {
    /// Takes what the listing says of `address` at `now_ms`, and
    /// gives whether it has read as ended for `ENDED_FOR_MS`.
    fn read(&mut self, address: &str, whole: bool, listed: &[Listed], now_ms: i64) -> bool {
        let near = |machine: &String| {
            let mut on = listed.iter().filter(|one| one.machine == *machine);
            on.clone().next().is_some() && on.all(|one| one.near)
        };
        let read = self.0.entry(address.to_owned()).or_default();
        let mut named = listed.iter().filter(|one| one.address == address);
        let ended = if named.clone().next().is_some() {
            read.machines = named.clone().map(|one| one.machine.clone()).collect();
            named.all(|one| one.chose_end && one.near)
        } else {
            !read.machines.is_empty() && read.machines.iter().all(near)
        };
        read.since = (whole && ended).then(|| read.since.unwrap_or(now_ms));
        read.since
            .is_some_and(|since| now_ms - since >= ENDED_FOR_MS)
    }
}

/// Takes out of `asks` the `thing` the session at `address` asked,
/// his answer to it let go: what was kept of it beside a first, and
/// the thing itself where a record says it, the next thing beside
/// it the record's first where it was that, as where its session
/// takes a first back (`Kept::taken_back`). A record that asked
/// nothing else goes whole.
fn gone_from(asks: &mut Vec<Stood>, address: &str, thing: &Value) {
    asks.retain_mut(|one| {
        if one.address != address {
            return true;
        }
        if one.beside() {
            return !same(&one.record, thing);
        }
        if !same(&one.record, thing) {
            if let Some(beside) = one.record["also"].as_array_mut() {
                beside.retain(|other| !same(other, thing));
            }
            return true;
        }
        let Some(next) = next_first(&one.record) else {
            return false;
        };
        *one = Stood {
            unheard: true,
            park: one.park.past(),
            listing: one.listing,
            askers: one.askers.clone(),
            ..Stood::new(address.to_owned(), next)
        };
        true
    });
}

impl Kept {
    /// Takes what the node's listing says of ends at `now_ms`: each
    /// record of a session (`listed`), whether the listing was read
    /// `whole`, and the last `words` of sessions that chose their
    /// end, by address. Gives the journal's lines of each answer let
    /// go, which say what was asked and answered, nothing else being
    /// left to: the thing answered goes (`gone_from`) once a record
    /// of the answer is written. One whose record can't be written
    /// stands again saying so. A look he marked seen goes too, in a
    /// seen's own line: it answered nothing, so no record is made.
    #[must_use = "its lines are the journal's"]
    pub fn ended(
        &mut self,
        whole: bool,
        listed: &[Listed],
        words: &HashMap<String, LastWord>,
        now_ms: i64,
    ) -> Vec<String> {
        let Self {
            asks,
            ended,
            gone,
            ungiven,
            ..
        } = self;
        ended.0.retain(|address, _| {
            let kept = |one: &super::Stood| one.address == *address;
            asks.iter().any(kept)
        });
        let mut read: HashMap<String, bool> = HashMap::new();
        let mut lines = Vec::new();
        let mut went: Vec<(String, Value)> = Vec::new();
        for one in asks.iter_mut() {
            let over = *read
                .entry(one.address.clone())
                .or_insert_with(|| ended.read(&one.address, whole, listed, now_ms));
            // One in the node's hands may yet be said taken.
            if !over || !one.owed() || one.flying(now_ms) {
                continue;
            }
            // A seen answered nothing: it goes with its look in a line
            // of its own, with no record and no count (seen.rs).
            if one.seen_owed() {
                lines.push(one.seen_unkept(ENDED));
                went.push((one.address.clone(), one.record.clone()));
                continue;
            }
            let took = words.get(&one.address).is_some_and(|word| {
                one.askers.0.contains(&word.session) && word.takes_back(&one.record)
            });
            let bore = one.unborne();
            gone.counted(ENDED, now_ms);
            // The record is on disk before its ask goes: with none,
            // the ask stands again as the one thing saying his answer
            // reached nobody.
            let stands = if ungiven.written(one, ENDED, now_ms) {
                went.push((one.address.clone(), one.record.clone()));
                None
            } else {
                Some(one.let_go(ENDED, now_ms))
            };
            let how = if took {
                " and took back what it asked"
            } else {
                ""
            };
            // Its row says it where the ask stands; where the ask
            // goes, or its session takes it back, this line does.
            lines.push(stands.filter(|_| !took).unwrap_or_else(|| {
                format!(
                    "agents: the person's answer kept for {} is let go, never given: its \
                     session ended{how}{bore}",
                    one.address
                )
            }));
        }
        for (address, thing) in went {
            gone_from(asks, &address, &thing);
        }
        self.unwritten |= !lines.is_empty();
        lines
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, answered_unheard, asks, served, unheard_with_two_beside};
    use super::super::ungiven::{FILE, Ungiven};
    use super::super::{GIVEN_AGAIN_MS, Heard};
    use super::*;

    const SIX_MINUTES: i64 = 360_000;

    /// A record of a session under `address` on the machine skiff, in
    /// reach: whether it `chose` its end.
    fn on_skiff(address: &str, chose: bool) -> Listed {
        Listed {
            address: address.to_owned(),
            machine: "skiff".to_owned(),
            chose_end: chose,
            near: true,
        }
    }

    /// The same of one out of reach.
    fn lost(address: &str, chose: bool) -> Listed {
        Listed {
            near: false,
            ..on_skiff(address, chose)
        }
    }

    /// No session's last word.
    fn unsaid() -> HashMap<String, LastWord> {
        HashMap::new()
    }

    /// What is served of SKIFF's ask at `now_ms`, its session unheard:
    /// nothing while his answer is kept for it.
    fn shown(kept: &mut Kept, now_ms: i64) -> Vec<Value> {
        served(kept, &[], Heard::Unheard, now_ms)
    }

    /// The ruled line of an answer let go whose ask stands again: of
    /// one whose record can't be written.
    fn stands_again() -> String {
        "agents: the person's answer kept for SKIFF is let go, never given, and what it \
         asks stands again saying so: \"its session ended\""
            .to_owned()
    }

    /// What a line says of SKIFF's question and his yes to it,
    /// answered `at`.
    fn yes_at(at: &str) -> String {
        format!(". It was asked (question) at {AT}. The person answered at {at}: chose \"Yes\"")
    }

    /// The ruled line of an answer let go for a session that ended,
    /// he having answered `at`: nobody is left to ask, so the ask
    /// goes and the line says what was asked and chosen.
    fn never_given(at: &str) -> String {
        format!(
            "agents: the person's answer kept for SKIFF is let go, never given: its session \
             ended{}",
            yes_at(at)
        )
    }

    /// Of each answer of his that stands as reaching nobody: whose,
    /// when he answered, and why.
    fn ungiven(kept: &Kept) -> Vec<(Value, Value, Value)> {
        let said = |one: &Value| {
            let of = |field: &str| one[field].clone();
            (of("address"), of("answeredAt"), of("answerRefused"))
        };
        kept.ungiven().records().iter().map(said).collect()
    }

    /// What `ungiven` gives of one answer of SKIFF's, answered `at`,
    /// let go for its session's end.
    fn ended_at(at: i64) -> Vec<(Value, Value, Value)> {
        vec![(json!("SKIFF"), json!(at), json!(ENDED))]
    }

    /// An answer kept for a session that chose its end reaches
    /// nobody: six minutes of that reading and it is let go, said in
    /// the ruled line, and counted by its why. Nobody is left to ask,
    /// so its ask goes, and a record of the answer stands in its
    /// place saying when he answered and why (DM2UB0, 2026-12-17).
    #[test]
    fn an_answer_kept_for_a_session_that_chose_its_end_is_let_go_six_minutes_on() {
        let listed = [on_skiff("SKIFF", true)];
        let mut kept = answered_unheard("aa");
        let first = kept.ended(true, &listed, &unsaid(), NOON + 1_000);
        let early = kept.ended(true, &listed, &unsaid(), NOON + 999 + SIX_MINUTES);
        let hidden = shown(&mut kept, NOON + 999 + SIX_MINUTES);
        let lines = kept.ended(true, &listed, &unsaid(), NOON + 1_000 + SIX_MINUTES);
        let back = shown(&mut kept, NOON + 1_000 + SIX_MINUTES);
        assert_eq!(
            (first, early, hidden.len(), lines),
            (
                vec![],
                vec![],
                0,
                vec![never_given("2026-12-15T12:00:00.002Z")]
            ),
            "an answer kept for a session that chose its end, as (the lines at first, a \
             millisecond short of six minutes, how many asks are shown then, the lines \
             at six minutes)"
        );
        assert_eq!(
            (
                back,
                ungiven(&kept),
                kept.to_give(NOON + 1_000 + SIX_MINUTES).len()
            ),
            (vec![], ended_at(NOON + 2), 0),
            "its ask didn't go with a record standing in its place that says when he \
             answered and why, or the answer was handed on"
        );
        let hour = kept.heard(&[], |_| Heard::Unheard, NOON + 3_700_000 + SIX_MINUTES);
        assert!(
            hour.iter()
                .any(|line| line.contains("1 \"its session ended\"")),
            "the answer let go wasn't counted by its why: {hour:?}"
        );
    }

    /// A session that may yet take the answer keeps it: one out of
    /// reach, one whose end was not chosen, another under the address
    /// that runs, and a listing not read whole, which says nothing.
    /// Six minutes begin anew with each such reading.
    #[test]
    fn an_answer_is_kept_while_a_session_may_yet_take_it() {
        let ended = [on_skiff("SKIFF", true)];
        let both = vec![on_skiff("SKIFF", true), on_skiff("SKIFF", false)];
        let breaks = [
            (false, ended.to_vec()),
            (true, vec![on_skiff("SKIFF", false)]),
            (true, vec![lost("SKIFF", true)]),
            (true, both),
        ];
        for (whole, listed) in breaks {
            let mut kept = answered_unheard("aa");
            let _ = kept.ended(true, &ended, &unsaid(), NOON + 1_000);
            let broken = kept.ended(whole, &listed, &unsaid(), NOON + 200_000);
            let again = kept.ended(true, &ended, &unsaid(), NOON + 1_000 + SIX_MINUTES);
            let hidden = shown(&mut kept, NOON + 1_000 + SIX_MINUTES);
            let then = kept.ended(true, &ended, &unsaid(), NOON + 1_000 + 2 * SIX_MINUTES);
            assert_eq!(
                (broken, again, hidden.len(), then.len()),
                (vec![], vec![], 0, 1),
                "a reading broken by (whole {whole}, {listed:?}) as (the lines at the \
                 break, six minutes from the first reading, how many asks are shown \
                 then, how many lines six minutes on from that)"
            );
        }
    }

    /// An address the listing names nowhere is ended only where the
    /// machine its session was last listed on is listed in reach:
    /// with that machine out of reach, named by no record, or never
    /// known, it is a matter of reach and the answer is kept.
    #[test]
    fn an_address_named_nowhere_is_ended_only_with_its_machine_in_reach() {
        let near = vec![on_skiff("BUOY", false)];
        let cases = [
            (true, near.clone(), 1),
            (true, vec![lost("BUOY", false)], 0),
            (true, vec![], 0),
            (false, near, 0),
        ];
        for (known, listed, let_go) in cases {
            let mut kept = answered_unheard("aa");
            if known {
                let _ = kept.ended(true, &[on_skiff("SKIFF", false)], &unsaid(), NOON + 500);
            }
            let _ = kept.ended(true, &listed, &unsaid(), NOON + 1_000);
            let lines = kept.ended(true, &listed, &unsaid(), NOON + 1_000 + SIX_MINUTES);
            assert_eq!(
                lines.len(),
                let_go,
                "an address named nowhere, its machine known {known} and the listing \
                 {listed:?}: {lines:?}"
            );
        }
    }

    /// Only the thing he answered goes: what its session asked
    /// beside it, which he never answered, stands on as an ask, the
    /// next of it first where the first went. Of an answer to a
    /// thing beside, that thing goes and the first stands.
    #[test]
    fn what_stands_beside_an_answer_let_go_for_an_ended_session_stands_on() {
        let listed = [on_skiff("SKIFF", true)];
        let first = json!({"want": format!("question@{AT}"), "value": "yes"});
        let next = json!({"want": "question@2026-12-15T12:00:05.000Z", "value": "yes"});
        let stands = [(first, "2026-12-15T12:00:05.000Z"), (next, AT)];
        for (answer, since) in stands {
            let (mut kept, ..) = unheard_with_two_beside();
            assert!(
                kept.answered("SKIFF", &answer, NOON + 2_000),
                "his yes wasn't kept"
            );
            let _ = kept.ended(true, &listed, &unsaid(), NOON + 3_000);
            let lines = kept.ended(true, &listed, &unsaid(), NOON + 3_000 + SIX_MINUTES);
            let back = shown(&mut kept, NOON + 3_000 + SIX_MINUTES);
            let beside = |one: &Value| one["also"].as_array().map_or(0, Vec::len);
            assert_eq!(
                (
                    lines.len(),
                    back.len(),
                    back.first().map(|one| &one["since"]),
                    back.first().map(beside),
                    back.first().map(|one| &one["answerRefused"]),
                    ungiven(&kept)
                ),
                (
                    1,
                    1,
                    Some(&json!(since)),
                    Some(1),
                    Some(&Value::Null),
                    ended_at(NOON + 2_000)
                ),
                "an answer to one of three things let go for an ended session, as (how \
                 many lines, how many asks are shown, since when the first of it, how \
                 many beside it, why it says an answer wasn't given, the records)"
            );
        }
    }

    /// Where the record can't be written, the ask stays to say the
    /// answer reached nobody, as it did before a record was kept:
    /// his answer is never let go with nothing on disk to say so.
    #[test]
    fn an_answer_whose_record_cannot_be_written_keeps_its_ask_standing() {
        let folder = std::env::temp_dir().join(format!("agents-ended-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder for the case");
        // A file where the records' folder would be: nothing is
        // written under it.
        fs::write(folder.join("file"), "").expect("a file in the way");
        let listed = [on_skiff("SKIFF", true)];
        let mut kept = answered_unheard("aa");
        kept.ungiven = Ungiven::kept_at(&folder.join("file").join(FILE)).0;
        let _ = kept.ended(true, &listed, &unsaid(), NOON + 1_000);
        let lines = kept.ended(true, &listed, &unsaid(), NOON + 1_000 + SIX_MINUTES);
        let back = shown(&mut kept, NOON + 1_000 + SIX_MINUTES);
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            (
                lines,
                back.len(),
                back.first().map(|one| &one["answeredAt"]),
                back.first().map(|one| &one["answerRefused"]),
                ungiven(&kept)
            ),
            (
                vec![stands_again()],
                1,
                Some(&json!(NOON + 2)),
                Some(&json!(ENDED)),
                vec![]
            ),
            "an answer whose record can't be written, as (the lines, how many asks are \
             shown, when and why its ask says, the records)"
        );
    }

    /// Where its session's last word names the ask no more, the ask
    /// goes at that making, a record of the answer standing in its
    /// place: the line says so and ends on what was asked and chosen,
    /// and the taking back finds nothing left to let go.
    #[test]
    fn an_answer_whose_ask_its_session_took_back_says_so_and_what_was_chosen() {
        let mut kept = Kept::default();
        let said = [asks("SKIFF", AT, "aa")];
        let _ = served(&mut kept, &said, Heard::Held, NOON);
        kept.said_by("SKIFF", &["skiff-1".to_owned()]);
        let _ = shown(&mut kept, NOON + 1);
        let yes = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            kept.answered("SKIFF", &yes, NOON + 2),
            "his yes wasn't kept"
        );
        let word = LastWord {
            session: "skiff-1".to_owned(),
            ended_ms: NOON + 1,
            still: Vec::new(),
        };
        let words = HashMap::from([("SKIFF".to_owned(), word.clone())]);
        let listed = [on_skiff("SKIFF", true)];
        let _ = kept.ended(true, &listed, &words, NOON + 1_000);
        let lines = kept.ended(true, &listed, &words, NOON + 1_000 + SIX_MINUTES);
        let taken = kept.taken_back("SKIFF", &word);
        assert_eq!(
            (
                lines,
                taken.len(),
                shown(&mut kept, NOON + 2_000 + SIX_MINUTES)
            ),
            (
                vec![format!(
                    "agents: the person's answer kept for SKIFF is let go, never given: its \
                     session ended and took back what it asked{}",
                    yes_at("2026-12-15T12:00:00.002Z")
                )],
                0,
                vec![]
            ),
            "an answer whose ask its session took back, as (the lines, how many lines its \
             taking back says, what is shown after)"
        );
        assert_eq!(
            ungiven(&kept),
            ended_at(NOON + 2),
            "no record stands of an answer whose ask its session took back"
        );
    }

    /// He may answer a row whose session ended long since: nothing
    /// is let go while nothing is owed, and his answer is let go at
    /// the next making, so its record stands at once saying why.
    #[test]
    fn an_answer_to_a_row_long_read_ended_is_let_go_at_the_next_making() {
        let listed = [on_skiff("SKIFF", true)];
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let _ = shown(&mut kept, NOON + 1);
        let _ = kept.ended(true, &listed, &unsaid(), NOON + 1_000);
        let unowed = kept.ended(true, &listed, &unsaid(), NOON + 1_000 + SIX_MINUTES);
        let late = NOON + 2 * SIX_MINUTES;
        let yes = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(kept.answered("SKIFF", &yes, late), "his yes wasn't kept");
        let lines = kept.ended(true, &listed, &unsaid(), late + 1_000);
        let back = shown(&mut kept, late + 1_000);
        assert_eq!(
            (unowed, lines, back, ungiven(&kept)),
            (
                vec![],
                vec![never_given("2026-12-15T12:12:00.000Z")],
                vec![],
                ended_at(late)
            ),
            "an answer to a row long read ended, as (the lines while nothing was owed, \
             the lines once he answered, what is shown, and the records)"
        );
    }

    /// An answer in the node's hands is let go only once its time
    /// there is past: the node may yet say it took it.
    #[test]
    fn an_answer_in_the_nodes_hands_is_not_let_go_that_second() {
        let listed = [on_skiff("SKIFF", true)];
        let mut kept = answered_unheard("aa");
        let _ = kept.ended(true, &listed, &unsaid(), NOON + 1_000);
        let handed = NOON + 1_000 + SIX_MINUTES;
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Held, handed);
        assert_eq!(kept.to_give(handed).len(), 1, "his answer wasn't handed");
        let flying = kept.ended(true, &listed, &unsaid(), handed + 10);
        let landed = kept.ended(true, &listed, &unsaid(), handed + GIVEN_AGAIN_MS);
        assert_eq!(
            (flying, landed.len()),
            (vec![], 1),
            "an answer in the node's hands, as (the lines while it was, how many once \
             its time was past)"
        );
    }
}
