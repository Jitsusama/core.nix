//! The hold of an ask while its session works its way back to it.
//!
//! An ask whose session was unheard, or began again, and is heard
//! without it stood `BACK_FOR_MS` from that hearing and left. A
//! session begun again inside a call starts, takes its turn up and
//! reaches the call again before it raises what it asked, and nothing
//! bounds that: one took 41 s, so its ask, 83 minutes old, left his
//! list at thirty and came back eleven seconds on as another that
//! rang (2026-12-18). What tells an ask taken back from one not yet
//! said again is that its session came to rest without it. So the ask
//! stands, unheard and silent, while that session is starting or in a
//! run (`Kept::runs`, as its presence says), and the thirty seconds
//! count only from the making that first hears it at rest, anew
//! where it is heard in a run again; `HELD_AT_MOST_MS` from the first
//! hearing it goes whatever its session does (DM2UB0, 2026-12-18).
//!
//! A session begun again says a question or a block under the stamp
//! it had, but a call run again raises its approval anew: another
//! start, want and count, the same words. Read by its id that was
//! another ask: the kept one left as its session asking something
//! else, and the new one rang. Whether an ask changed is its sum's to
//! say and never its start's alone, so such an ask with no answer of
//! his, saying and showing what the kept one did, is that one said
//! again (`Stood::said_anew_in`): the kept one takes the record, and
//! it is served ringing nothing for as long as that raising stands,
//! one bell being all an ask has. Its row is named by the new start,
//! and aged by it too unless its session says when the ask first
//! stood (`firstSince`, wants.rs), which only it can: the counted
//! line says which, so the rows whose age moved can be told apart.
//!
//! One ask said again so does ring: one he had answered by a line
//! (`writtenTo`, unrun.rs) that its session, begun again, says bare
//! of that mark. It asks after his answer, and he had reason to think
//! it done, so one bell more is owed it; said with the mark still, it
//! is the answered ask it was, silent (DM2UB0, 2026-12-18). A harness
//! that keeps no mark through a start says the old ask bare, which
//! then rings once for what is the same ask: one bell too many, never
//! one too few.
//!
//! Both ends are counted in the journal, a line each, where its
//! session is known to have begun again: said again, or left.

use serde_json::{Value, json};

use super::{BACK_FOR_MS, HELD_AT_MOST_MS, Kept, Stood, capitals, left, quoted, same};
use super::{first_asked, shows_alike, sums_alike};
use crate::clock;

/// The key an entry of the file bears where the raising its ask
/// stands at was said after its session began again, in place of one
/// that went by the bell before, and no entry else: the shell never
/// heard that raising ring, so served ringing by a daemon started
/// again it would sound as a new ask.
const SAID_AGAIN: &str = "saidAgainAfterAStart";

/// How an ask stands by its session beginning again. All but whether
/// its raising was said again so is held in memory alone, and is no
/// part of whether two asks kept are the same: a daemon started again
/// knows of no run, and holds as it did before this was kept.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hold {
    /// When its session, unheard before or begun again, was first
    /// heard without it; none while it is unheard or asks.
    since: Option<i64>,
    /// Whether that session is starting or in a run, as last told.
    turning: bool,
    /// Whether its session began again since it last said the ask.
    began: bool,
    /// Whether the raising it stands at was said after its session
    /// began again, in place of one that went by the bell before.
    again: bool,
}

impl PartialEq for Hold {
    fn eq(&self, other: &Self) -> bool {
        self.again == other.again
    }
}

impl Hold {
    /// Writes into an ask's `entry` of the file what a daemon started
    /// again reads of it (`read`).
    pub(super) fn written(self, entry: &mut Value) {
        if self.again {
            entry[SAID_AGAIN] = json!(true);
        }
    }

    /// What an ask's entry of the file, `said`, keeps of it.
    pub(super) fn read(said: &Value) -> Self {
        Self {
            again: said[SAID_AGAIN] == true,
            ..Self::default()
        }
    }

    /// Whether what it stands at went by the bell as another raising,
    /// so it rings nothing.
    pub(super) fn rang(self) -> bool {
        self.again
    }

    /// Whether its session is starting or in a run, as last told.
    pub(super) fn turning(self) -> bool {
        self.turning
    }

    /// When a hold that goes ends at the latest; none where none goes.
    fn ends(self) -> Option<i64> {
        self.since.map(|first| first + HELD_AT_MOST_MS)
    }

    /// Whether its session is starting or in a run at `now_ms`, a
    /// hold that began at `first` not yet at its end.
    pub(super) fn turns_on(self, first: i64, now_ms: i64) -> bool {
        self.turning && now_ms - first < HELD_AT_MOST_MS
    }
}

impl Stood {
    /// Takes that its session is unheard: it is kept as one whose
    /// session is, and neither its time back nor a hold goes.
    pub(super) fn goes_unheard(&mut self) {
        self.unheard = true;
        self.back_at = None;
        self.hold.since = None;
    }

    /// Whether it stands on at `now_ms`, its session heard without
    /// it: while that session is starting or in a run, and for
    /// `BACK_FOR_MS` from when it is first heard at rest, counted
    /// anew after each run, but never past `HELD_AT_MOST_MS` from
    /// the first hearing.
    pub(super) fn held_on(&mut self, now_ms: i64) -> bool {
        let first = *self.hold.since.get_or_insert(now_ms);
        if now_ms - first >= HELD_AT_MOST_MS {
            return false;
        }
        if self.hold.turning {
            self.back_at = None;
            return true;
        }
        let back = *self.back_at.get_or_insert(now_ms);
        now_ms - back < BACK_FOR_MS
    }

    /// When its hold ends at the latest, for the rows to be made
    /// again then with nothing heard (`Stood::due`); none where none
    /// goes: it is heard without it, unanswered, and no thing kept
    /// beside a first.
    pub(super) fn hold_ends(&self) -> Option<i64> {
        let held = self.unheard && self.answer.is_none() && !self.beside();
        self.hold.ends().filter(|_| held)
    }

    /// The journal's line as it leaves at `now_ms` at its hold's end,
    /// where its session is known to have begun again; none of any
    /// other, whose leaving says all there is (left.rs).
    pub(super) fn held_out(&self, now_ms: i64) -> Option<String> {
        let how = if self.hold.turning {
            "its session still starting or in a run"
        } else {
            "its session at rest without it"
        };
        let line = || format!("{}, {how}", self.held("left at the hold's end", now_ms));
        self.hold.began.then(line)
    }

    /// A line of a hold that came to `end` at `now_ms`: that it was
    /// one and how it ended, in the words each end is counted by,
    /// then whose ask it held, of what kind, asked when, and for how
    /// long.
    fn held(&self, end: &str, now_ms: i64) -> String {
        let first = self.hold.since.unwrap_or(now_ms);
        format!(
            "agents: an ask held while its session began again: {end} ({}'s {} at {}, held \
             {} s)",
            self.address,
            quoted(left::kind(&self.record)),
            quoted(self.record["since"].as_str().unwrap_or("")),
            (now_ms - first) / 1000
        )
    }

    /// Whether `record`, made of its address now, is it said again
    /// by a session that began again, whatever id, count or start
    /// that session says it under: it has no answer of his, which
    /// finds its ask by other rules (`Kept::asked`), and the record
    /// sums and shows as it does. One said otherwise is another ask.
    pub(super) fn said_anew_in(&self, record: &Value) -> bool {
        self.hold.began
            && self.answer.is_none()
            && !self.beside()
            && sums_alike(&self.record, record)
            && shows_alike(&self.record, record)
    }

    /// Takes that its session says it at `now_ms`, as `record`, before
    /// that record is kept in its place, and gives the journal's line
    /// where that session had begun again since it last did and the
    /// ask was held for it, heard without it at some making, or is
    /// said under another start: one said again under its own start
    /// before any making heard it without stood through nothing, and
    /// a harness laid anew would write a line for every such ask
    /// (KP0L6A, 2026-12-18). Under another start the line says whether
    /// the ask is aged from that start too, or as it was, its session
    /// saying it first stood no later than what was kept did
    /// (`aged_as`). The hold ends. A raising other than the one kept
    /// rings nothing where it is said after such a start and says and
    /// shows what that one did, unless the kept one bore the mark of a
    /// line of his (`writtenTo`) and this bears none, which asks after
    /// his answer; and as its record says otherwise.
    pub(super) fn said_from_hold(&mut self, record: &Value, now_ms: i64) -> Option<String> {
        let was = std::mem::take(&mut self.hold);
        let alike = sums_alike(&self.record, record) && shows_alike(&self.record, record);
        let very = same(&self.record, record);
        let written = |one: &Value| one["writtenTo"].is_string();
        let asks_after_his_answer = written(&self.record) && !written(record);
        self.hold.again = if very {
            was.again
        } else {
            was.began && alike && !asks_after_his_answer
        };
        let (start, now) = (&self.record["since"], &record["since"]);
        if !was.began || (was.since.is_none() && start == now) {
            return None;
        }
        self.hold.since = was.since;
        let line = self.held("said again inside the hold", now_ms);
        self.hold.since = None;
        if start == now {
            return Some(line);
        }
        let said = quoted(now.as_str().unwrap_or(""));
        Some(if aged_as(&self.record, record) {
            format!(
                "{line}, named from now by the start its session says, {said}, and aged as \
                 it was"
            )
        } else {
            format!("{line}, named and aged from now by the start its session says, {said}")
        })
    }
}

/// Whether `record`, said in place of `kept`, has waited on him as
/// long as that one had: each says when it was first asked
/// (`first_asked`), and `record` says a time no later.
fn aged_as(kept: &Value, record: &Value) -> bool {
    let first = |one: &Value| first_asked(one).and_then(|at| clock::ms_of(&json!(at)));
    matches!((first(kept), first(record)), (Some(was), Some(now)) if now <= was)
}

impl Kept {
    /// Takes what the node's listing says of the runs under each
    /// address, before what the sessions ask is heard: the addresses
    /// whose session `began` again since it asked, in another run
    /// than any that did, and those under which a session is
    /// `turning`, starting or in a run.
    pub fn runs(&mut self, began: &[String], turning: &[String]) {
        let among =
            |all: &[String], one: &Stood| all.iter().any(|each| capitals(each) == one.address);
        for one in &mut self.asks {
            one.hold.turning = among(turning, one);
            one.hold.began |= !one.beside() && among(began, one);
        }
    }

    /// Whether an ask is held while its session works its way back to
    /// it: what its session says of its runs is then weighed at each
    /// turn (sources.rs's `keep_wants_unless_spared`).
    #[must_use]
    pub fn holds_on(&self) -> bool {
        let held = |one: &Stood| one.hold_ends().is_some() || one.yes_waits_a_run();
        self.asks.iter().any(held)
    }

    /// Whether an ask is kept under `address`.
    #[must_use]
    pub fn keeps(&self, address: &str) -> bool {
        let address = capitals(address);
        self.asks.iter().any(|one| one.address == address)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, asks, started_again};
    use super::super::{BACK_FOR_MS, HELD_AT_MOST_MS, Heard, Kept};
    use crate::pained::{self, Pain};

    /// SKIFF's address, as the keep is told of the runs under it.
    fn skiff() -> [String; 1] {
        ["SKIFF".to_owned()]
    }

    /// SKIFF's question kept at noon, its session begun again and
    /// heard without it five seconds on, starting or in a run.
    fn held_at_five() -> Kept {
        let mut kept = Kept::default();
        let _ = kept.heard(&[asks("SKIFF", AT, "aa")], |_| Heard::Without, NOON);
        kept.runs(&skiff(), &skiff());
        let lines = kept.heard(&[], |_| Heard::Anew, NOON + 5_000);
        assert_eq!(
            lines,
            Vec::<String>::new(),
            "an ask held as its session began again said a line"
        );
        kept
    }

    /// The line of a hold `secs` long that came to `end`.
    fn held(end: &str, secs: i64) -> String {
        format!(
            "agents: an ask held while its session began again: {end} (SKIFF's question at \
             {AT}, held {secs} s)"
        )
    }

    /// How a line says a hold ended with its ask said again, and
    /// with its ask gone.
    const SAID: &str = "said again inside the hold";
    const LEFT: &str = "left at the hold's end";

    /// The ask said again after its session began again is counted in
    /// the journal by one line, under whatever start and count that
    /// session says it, and no line says an ask left; the line says
    /// the start its row is named and aged by from then, where that
    /// moved. It is the one record served, ringing nothing, for as
    /// long as that raising stands, past a start of the daemon too,
    /// and rings as its record says once its session raises it again.
    #[test]
    fn an_ask_said_again_from_its_hold_is_counted_once_and_rings_nothing() {
        let mut kept = held_at_five();
        kept.runs(&[], &skiff());
        let on = kept.heard(&[], |_| Heard::Without, NOON + 5_000 + BACK_FOR_MS);
        let start = "2026-12-15T12:00:38.000Z";
        let mut first = asks("SKIFF", start, "aa");
        first["firstSince"] = json!(AT);
        let aged = held_at_five().heard(&[first], |_| Heard::Without, NOON + 38_700);
        assert_eq!(
            aged,
            vec![format!(
                "{}, named from now by the start its session says, {start}, and aged as it was",
                held(SAID, 33)
            )],
            "the lines as an ask is said again under another start by a session that says \
             it first stood when the kept one did"
        );
        let mut again = asks("SKIFF", start, "aa");
        again["answers"]["raised"] = json!(9);
        let said = kept.heard(
            std::slice::from_ref(&again),
            |_| Heard::Without,
            NOON + 38_700,
        );
        let line = format!(
            "{}, named and aged from now by the start its session says, {start}",
            held(SAID, 33)
        );
        let served = kept.standing(vec![again.clone()]);
        let rings: Vec<&Value> = served.iter().map(|one| &one["rings"]).collect();
        assert_eq!(
            (on, said, rings),
            (Vec::new(), vec![line], vec![&json!(false)]),
            "an ask said again 33.7 s after its session, begun again, was first heard \
             without it, as (the lines while it was held past thirty seconds, the lines \
             as it was said again, whether each record served rings)"
        );
        let _ = kept.heard(
            std::slice::from_ref(&again),
            |_| Heard::Without,
            NOON + 40_000,
        );
        let stands = kept.standing(vec![again.clone()]);
        let (started, _, entry) = started_again(&mut kept, "wants-held-again");
        let read = started.standing(vec![again.clone()]);
        assert_eq!(
            (&entry["saidAgainAfterAStart"], &read[0]["rings"]),
            (&json!(true), &json!(false)),
            "as (what the file keeps of it, whether a daemon started again serves it ringing)"
        );
        again["answers"]["raised"] = json!(10);
        let raised = kept.heard(
            std::slice::from_ref(&again),
            |_| Heard::Without,
            NOON + 50_000,
        );
        let anew = kept.standing(vec![again]);
        assert_eq!(
            (&stands[0]["rings"], raised, &anew[0]["rings"]),
            (&json!(false), Vec::new(), &json!(true)),
            "as (whether it rings at a later making, the lines as its session raises it \
             again, whether that raising rings)"
        );
    }

    /// An ask he had answered by a line (`writtenTo`) whose session
    /// began again and says it under another start: bare of the mark it
    /// asks after his answer and rings once, as its record says, past a
    /// start of the daemon too; with the mark still it is the answered
    /// ask it was, silent, and says when his line came. One no line
    /// came to stays silent, a restart being no rising.
    #[test]
    fn an_answered_ask_said_again_after_a_start_rings_only_where_it_asks_anew() {
        let start = "2026-12-15T12:00:38.000Z";
        let came = json!("2026-12-15T12:00:02.000Z");
        let said_again = |was_marked: bool, marked: bool| {
            let mut first = asks("SKIFF", AT, "aa");
            let mut again = asks("SKIFF", start, "aa");
            again["firstSince"] = json!(AT);
            if was_marked {
                first["writtenTo"] = came.clone();
            }
            if marked {
                again["writtenTo"] = came.clone();
            }
            let mut kept = Kept::default();
            let _ = kept.heard(&[first], |_| Heard::Without, NOON);
            kept.runs(&skiff(), &skiff());
            let _ = kept.heard(&[], |_| Heard::Anew, NOON + 5_000);
            let _ = kept.heard(
                std::slice::from_ref(&again),
                |_| Heard::Without,
                NOON + 38_700,
            );
            let served = kept.standing(vec![again.clone()]);
            let (started, _, entry) = started_again(&mut kept, "wants-held-answered");
            let read = started.standing(vec![again]);
            (
                served[0]["rings"].clone(),
                served[0]["writtenTo"].clone(),
                entry["saidAgainAfterAStart"].clone(),
                read[0]["rings"].clone(),
            )
        };
        assert_eq!(
            [
                said_again(true, false),
                said_again(true, true),
                said_again(false, false)
            ],
            [
                (json!(true), Value::Null, Value::Null, json!(true)),
                (json!(false), came.clone(), json!(true), json!(false)),
                (json!(false), Value::Null, json!(true), json!(false)),
            ],
            "an ask said again under another start after its session began again, where (he \
             had answered it and it is said bare, he had and it bears the mark still, no \
             line came to it), each as (whether it rings, when it says his line came, what \
             the file keeps of its saying again, whether a daemon started again serves it \
             ringing)"
        );
    }

    /// One said again under the stamp it had, as a question its
    /// harness keeps through a start is, is counted the same, and its
    /// line names no other start. One said again so before any making
    /// heard its session without it was held through nothing, and is
    /// counted by no line; under another start it is, as held no time.
    #[test]
    fn an_ask_said_again_under_its_own_start_is_counted_too() {
        let begun = |again: &Value| {
            let mut kept = Kept::default();
            let _ = kept.heard(&[asks("SKIFF", AT, "aa")], |_| Heard::Without, NOON);
            kept.runs(&skiff(), &skiff());
            kept.heard(
                std::slice::from_ref(again),
                |_| Heard::Without,
                NOON + 5_000,
            )
        };
        let start = "2026-12-15T12:00:04.000Z";
        let moved = format!(
            "{}, named and aged from now by the start its session says, {start}",
            held(SAID, 0)
        );
        assert_eq!(
            (
                begun(&asks("SKIFF", AT, "aa")),
                begun(&asks("SKIFF", start, "aa"))
            ),
            (Vec::new(), vec![moved]),
            "the lines as an ask is said again at the first making that hears its session \
             begun again, as (under its own start, under another)"
        );
        let mut kept = held_at_five();
        let again = asks("SKIFF", AT, "aa");
        let said = kept.heard(
            std::slice::from_ref(&again),
            |_| Heard::Without,
            NOON + 9_000,
        );
        assert_eq!(
            said,
            vec![held(SAID, 4)],
            "the lines as an ask held four seconds is said again under its own start"
        );
    }

    /// An ask its session, begun again, says otherwise is another: the
    /// kept one leaves as one whose session asks something else, the
    /// hold counts nothing, and the new one rings.
    #[test]
    fn an_ask_said_otherwise_from_its_hold_is_another_and_rings() {
        let mut kept = held_at_five();
        let other = asks("SKIFF", "2026-12-15T12:00:38.000Z", "bb");
        let said = kept.heard(
            std::slice::from_ref(&other),
            |_| Heard::Without,
            NOON + 38_700,
        );
        let served = kept.standing(vec![other]);
        assert_eq!(
            (said, &served[0]["rings"]),
            (
                vec![format!(
                    "agents: SKIFF's question at {AT} left: its session asks something else now"
                )],
                &json!(true)
            ),
            "an ask whose session, begun again, asks something that sums otherwise, as \
             (the lines, whether what it asks now rings)"
        );
    }

    /// An ask whose session rests without it after its run leaves
    /// thirty seconds on, and one whose session is in a run still
    /// five minutes after it was first heard without it leaves then:
    /// each counted by one line beside the line of its leaving, which
    /// is the pain it was. The rows are due again as either ends.
    #[test]
    fn an_ask_that_leaves_at_its_holds_end_is_counted_and_is_the_pain_it_was() {
        let left =
            format!("agents: SKIFF's question at {AT} left: its session came back without it");
        let mut rests = held_at_five();
        let most = rests.wait(NOON + 5_000);
        rests.runs(&[], &[]);
        let rested = NOON + 50_000;
        let on = rests.heard(&[], |_| Heard::Without, rested);
        let due = rests.wait(rested);
        let gone = rests.heard(&[], |_| Heard::Without, rested + BACK_FOR_MS);
        let counted = format!("{}, its session at rest without it", held(LEFT, 75));
        assert_eq!(
            (most, on, due, &gone),
            (
                Some(Duration::from_millis(HELD_AT_MOST_MS.unsigned_abs())),
                Vec::new(),
                Some(Duration::from_millis(BACK_FOR_MS.unsigned_abs())),
                &vec![counted, left.clone()]
            ),
            "an ask whose session rested without it 45 s after it was first heard so, as \
             (how long until the rows are due while it is in a run, the lines as it first \
             rests, how long until they are due then, the lines thirty seconds on)"
        );
        let _ = pained::said();
        pained::say(gone, &rests.pained());
        assert_eq!(
            pained::said(),
            vec![(left.clone(), Pain::CameBack)],
            "the pains among the lines of an ask leaving at its hold's end"
        );
        let mut long = held_at_five();
        let ends = NOON + 5_000 + HELD_AT_MOST_MS;
        let within = long.heard(&[], |_| Heard::Without, ends - 1);
        let gone = long.heard(&[], |_| Heard::Without, ends);
        let counted = format!(
            "{}, its session still starting or in a run",
            held(LEFT, 300)
        );
        assert_eq!(
            (within, gone),
            (Vec::new(), vec![counted, left]),
            "an ask whose session is in a run still five minutes after it was first heard \
             without it, as (the lines a millisecond short of that, the lines then)"
        );
    }

    /// An ask whose session came back without it and is not known to
    /// have begun again is held by the same rule and counted by no
    /// line of a hold: nothing says its session began again.
    #[test]
    fn an_ask_whose_session_is_not_known_to_have_begun_again_counts_no_hold() {
        let mut kept = Kept::default();
        let _ = kept.heard(&[asks("SKIFF", AT, "aa")], |_| Heard::Unheard, NOON);
        let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1_000);
        kept.runs(&[], &skiff());
        let _ = kept.heard(&[], |_| Heard::Without, NOON + 5_000);
        let on = kept.heard(&[], |_| Heard::Without, NOON + 5_000 + BACK_FOR_MS);
        let again = asks("SKIFF", AT, "aa");
        let said = kept.heard(
            std::slice::from_ref(&again),
            |_| Heard::Without,
            NOON + 40_000,
        );
        assert_eq!(
            (on, said),
            (Vec::new(), Vec::new()),
            "an ask back from unheard whose session is in a run, as (the lines thirty \
             seconds on, the lines as it is said again)"
        );
    }
}
