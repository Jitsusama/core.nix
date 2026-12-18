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
//!
//! Not so where the session that asked ended and another began
//! under its address (`Kept::begun`): that one says its presence
//! before it raises again what it was asking, and settled nothing
//! by being heard without the gate. His yes then stands for the
//! time a session back without its ask is given, and goes only to
//! the gate raised under the id and the raising his row showed, as
//! a guard's held row raised again at a start is, its answers
//! marked by the act it holds (the harness's lib/guardian/wanted.ts).
//! No yes is taken on like words: a gate's sum is of what it shows
//! and offers, never of the act it gates, so a gate in the same
//! words raised afresh is asked of him again (VV0WMB, 2026-12-17).
//!
//! A yes let go is said never given only where that is known. The
//! node taking a handing says it took it for a session under the
//! address, never which session read it: where it took one as
//! another session began, the yes stands owed that session and,
//! let go, is said as one that may have gone (`Stood::may_have_gone`;
//! DM2UB0, 2026-12-17). So is one the node took before its session
//! went unheard or ended, and one the node said nothing of, each
//! where it is let go for its age too (`Stood::old_yes_gone`). And a
//! yes that is with the node is let go by nothing its session says
//! until the node's word of it is heard (`Stood::with_the_node`).
//!
//! Long because more than two thirds of it is its cases: when a yes
//! kept for reach stands, when it is let go and what is said of it
//! then are one table, and each row of it has a case, which walks
//! the keep through the makings that lead to that row.

use std::collections::HashMap;

use serde_json::Value;

use super::{
    BACK_FOR_MS, HELD_AT_MOST_MS, Kept, Out, Reach, Stood, capitals, let_go, own_words, quoted,
    raised, said_why,
};

/// How a yes kept for reach ended: its session heard, raising no
/// gate of that kind and asking him nothing.
pub(super) const NO_MORE: &str = "its session is heard again and raises that gate no more";

/// As `NO_MORE`, its session asking him something else.
pub(super) const ELSE: &str = "its session asks something else now and raises that gate no more";

/// How a yes kept for reach ended where another session began under
/// its address than the one that asked, and raised no gate of that
/// kind in the time it was given to.
pub(super) const BEGUN: &str =
    "another session began under its address and raises that gate no more";

/// As `BEGUN`, that session asking him something else.
pub(super) const BEGUN_ELSE: &str =
    "another session began under its address and asks something else";

/// As `BEGUN`, of a yes the node took as that session began: it
/// may have gone to the one that asked, or to that one.
pub(super) const TOOK_BEGUN: &str = "the node took it as another session began under its \
    address, which raises that gate no more";

/// As `TOOK_BEGUN`, that session asking him something else.
pub(super) const TOOK_BEGUN_ELSE: &str =
    "the node took it as another session began under its address, which asks something else";

/// Whether the node said it took his answer kept, which is owed
/// again since: never, before its session went unheard or ended
/// (`Stood::owed_again`), or as its yes waited on another session
/// begun under its address (`Stood::took_as_begun`). Kept in memory alone,
/// as who asked is, and for the ask as it was last made (`said_by`):
/// a gate said again at the raising his row showed was answered by
/// nobody, a session that reads a yes raising it no more.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Went {
    #[default]
    Never,
    Before,
    AsBegan,
}

/// How a yes that may have gone ended, its session heard without the
/// gate: past the time a yes stays owed (kept.rs's `YES_STANDS_MS`).
pub(super) const OLD: &str = "it was more than twelve hours old";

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
        self.reach == Reach::Beyond && self.owed() && self.gate()
    }

    /// The journal's line as that yes is let go at `now_ms`, `how`
    /// saying what its session does now: whose it was, the gate's
    /// kind and since when it stood, and how long the yes was kept.
    /// It says never given only of one that never went, and that
    /// its machine was out of reach only of one kept for reach.
    pub(super) fn yes_let_go(&self, how: &str, now_ms: i64) -> String {
        let at = self
            .answer
            .as_ref()
            .and_then(|answer| answer["at"].as_i64());
        let kept = at.map_or(0, |at| now_ms - at) / 1_000;
        let went = if self.may_have_gone() {
            "and may have gone"
        } else {
            "never given"
        };
        let reach = if self.reach == Reach::Beyond {
            " while its machine was out of reach"
        } else {
            ""
        };
        format!(
            "agents: the person's yes kept for {}{reach} is let go, {went}: {how}. It was \
             to what it asked (approval) at {}, and was kept {kept} s",
            self.address,
            quoted(self.record["since"].as_str().unwrap_or(""))
        )
    }

    /// The journal's line as his yes, twelve hours old or more, is
    /// let go at `now_ms`, its session heard without the gate, where
    /// it may have gone: none where it never went, which the keep
    /// says in the line it had (`Kept::heard`).
    pub(super) fn old_yes_gone(&self, now_ms: i64) -> Option<String> {
        self.may_have_gone()
            .then(|| self.yes_let_go(OLD, now_ms) + &self.unborne())
    }

    /// Whether that yes, let go now, may have gone to a session all
    /// the same: the node said it took it, and nothing says the
    /// session it took it for read it, or it was handed the node,
    /// which said nothing of it since. What says a yes was never
    /// given, the journal's line or a record made of it, asks this
    /// first.
    pub(super) fn may_have_gone(&self) -> bool {
        self.askers.2 != Went::Never || self.out != Out::No
    }

    /// How that yes stands at `now_ms`, its address heard and asking
    /// him nothing: the journal's line where it is let go, none
    /// where it stands on. Its session heard again without the gate
    /// settled it another way, and the yes goes at once. Where
    /// another session began under its address, which the loop says
    /// of the address (`anew`) or the keep found (`Kept::begun`), it
    /// stands `BACK_FOR_MS` from then, kept as an unheard session's
    /// is, and for as long past that as that session is starting or
    /// in a run, to the end an ask held so has (held.rs): the gate is
    /// raised again only once its session reaches it, and the yes
    /// waits no longer than its row would. It goes saying so. One
    /// that is with the node stands until the node says how its
    /// handing went (`with_the_node`).
    pub(super) fn yes_unasked(&mut self, anew: bool, now_ms: i64) -> Option<String> {
        if anew {
            self.awaits_another(now_ms);
        }
        let how = match self.waits_another() {
            Some(began) if now_ms - began < BACK_FOR_MS || self.hold.turns_on(began, now_ms) => {
                self.unheard = true;
                return None;
            }
            _ if self.with_the_node(now_ms) => return None,
            Some(_) if self.askers.2 == Went::AsBegan => TOOK_BEGUN,
            Some(_) => BEGUN,
            None => NO_MORE,
        };
        Some(self.yes_let_go(how, now_ms) + &self.unborne())
    }

    /// Whether that yes waits on another session begun under its
    /// address that is starting or in a run (`yes_unasked`).
    pub(super) fn yes_waits_a_run(&self) -> bool {
        self.waits_another().is_some() && self.hold.turning()
    }

    /// When that yes, waiting on another session begun under its
    /// address, goes at the latest, for the rows to be made again
    /// then with nothing heard (`Stood::due`); none where it waits
    /// on none.
    pub(super) fn yes_waits_until(&self) -> Option<i64> {
        let began = self.waits_another()?;
        let most = if self.hold.turning() {
            HELD_AT_MOST_MS
        } else {
            BACK_FOR_MS
        };
        Some(began + most)
    }

    /// Whether that yes is with the node at `now_ms`, how its
    /// handing went not heard yet. A session that reads a yes
    /// raises its gate no more, and what it says next can be heard
    /// before the node says it took the handing: the yes is let go
    /// by nothing its session says until the node's word is heard,
    /// or the time given it to come has passed.
    pub(super) fn with_the_node(&self, now_ms: i64) -> bool {
        self.yes_for_reach() && self.flying(now_ms)
    }

    /// The why a record of that yes shows him where it is let go as
    /// its address asks him nothing, or `something_else`: that its
    /// session is back, or, where another began under its address
    /// (`waits_another`), that a new session took its place, its
    /// own not being back at all (VV0WMB, 2026-12-17).
    pub(super) fn back_why(&self, something_else: bool) -> &'static str {
        match (self.waits_another().is_some(), something_else) {
            (true, false) => super::ungiven::NEW_WITHOUT,
            (true, true) => super::ungiven::NEW_ASKING_ELSE,
            (false, false) => super::ungiven::BACK_WITHOUT,
            (false, true) => super::ungiven::BACK_ASKING_ELSE,
        }
    }

    /// The why its row shows him where that answer was turned back:
    /// that its session did, or, where another began under its
    /// address (`waits_another`), that a new session took its place
    /// and did, which of the two wrote the receipt not being known
    /// (VV0WMB, 2026-12-17).
    pub(super) fn turned_why(&self) -> &'static str {
        match self.waits_another() {
            Some(_) => super::turned::BY_NEW,
            None => super::let_go::TURNED,
        }
    }

    /// Since when that yes waits on another session that began
    /// under its address; none where it waits on none. The wait is
    /// marked as it starts (`awaits_another`) and is that one for as
    /// long as the time it set stands: an ask's time is set for a row
    /// shown on while its session stood back without it too, and a
    /// yes pressed on that row waits on nobody.
    fn waits_another(&self) -> Option<i64> {
        self.back_at.filter(|began| self.askers.1 == Some(*began))
    }

    /// Starts the wait of that yes at `now_ms`, where none goes:
    /// another session began under its address. A handing with the
    /// node then is heard out (`took_as_begun`), since the node may
    /// yet take it for either session.
    fn awaits_another(&mut self, now_ms: i64) -> bool {
        if self.waits_another().is_some() {
            return false;
        }
        self.askers.1 = Some(now_ms);
        self.back_at = Some(now_ms);
        true
    }

    /// Puts his answer the node took back as owed: its session went
    /// unheard, or ended and another began, before anything says it
    /// read it. That the node took it is marked, so a yes kept for
    /// reach let go later is never said never given. Not so a yes
    /// to a gate its session said it read, which is spent and owed
    /// nobody again (passed.rs).
    pub(super) fn owed_again(&mut self) {
        if self.spent() {
            return;
        }
        if std::mem::take(&mut self.taken) && self.askers.2 == Went::Never {
            self.askers.2 = Went::Before;
        }
    }

    /// Takes that the node took his answer handed it, and gives
    /// whether that leaves it owed: a yes that waits on another
    /// session begun under its address is owed that one still, the
    /// one that asked having perhaps ended with it, and is marked
    /// as one the node took. Any other is taken, and owed no more.
    pub(super) fn took_as_begun(&mut self) -> bool {
        let waits = self.waits_another().is_some();
        if waits {
            self.askers.2 = Went::AsBegan;
        }
        waits
    }

    /// The journal's line as that yes is let go at `now_ms`, its
    /// address asking him something else: by its session, or by
    /// another that began under its address.
    pub(super) fn yes_asked_else(&self, now_ms: i64) -> String {
        let how = match self.waits_another() {
            Some(_) if self.askers.2 == Went::AsBegan => TOOK_BEGUN_ELSE,
            Some(_) => BEGUN_ELSE,
            None => ELSE,
        };
        self.yes_let_go(how, now_ms) + &self.unborne()
    }
}

impl Stood {
    /// Lets go his answer just kept for it, at `now_ms`, as one
    /// pressed on another raising than it stands at now, which the
    /// node wouldn't hand on for `why`: the ask stands saying when
    /// he answered and that it was asked again since, his own words
    /// on it where he typed (`let_go`). Gives the journal's line,
    /// which ends on who asked, what, and what he chose: no session
    /// is handed it, so the line and the row are all that say it.
    fn asked_again(&mut self, why: &str, now_ms: i64) -> String {
        let bore = self.unborne();
        let _ = self.let_go(let_go::ASKED_AGAIN, now_ms);
        format!(
            "agents: the person's answer to {}, which the node wouldn't hand on ({why}), \
             found nothing unanswered to be kept for: its session raises that ask anew, \
             another raising than the one the person answered, so it is asked of them \
             again{bore}",
            self.address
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

    /// Takes the sessions that say a presence under each address at
    /// `now_ms` (`saying`), each by its key in the node's listing,
    /// before what they ask is heard, and starts the wait of each
    /// yes kept for reach under an address where some do and none is
    /// a session that asked its gate (`said_by`): that session ended
    /// and another began there (`Stood::yes_unasked`). The loop says
    /// as much only of an address that asked at the making before,
    /// which one out of reach past a redial did not. A daemon
    /// started since holds nobody as having asked, so it starts no
    /// wait, and a session that asked, still listed, is still there.
    pub fn begun(&mut self, saying: &HashMap<String, Vec<String>>, now_ms: i64) {
        for one in &mut self.asks {
            let askers = &one.askers.0;
            let other = saying.get(&one.address).is_some_and(|now| {
                let asked = askers.iter().any(|asker| now.contains(asker));
                !now.is_empty() && !askers.is_empty() && !asked
            });
            if other && one.yes_for_reach() {
                self.unwritten |= one.awaits_another(now_ms);
            }
        }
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
    ///
    /// Such an answer names the raising it was pressed on (`raised`,
    /// wants.rs's `answer_told`), which is held nowhere once read:
    /// what is kept says its ask's raising. The loop lays it a turn
    /// after the press, and its session may have raised the ask
    /// again between the two. It is then kept nowhere and handed
    /// nobody, his answer being to the raising his row showed him,
    /// and the ask stands saying so (`asked_again`). Before, it was
    /// kept for the ask at whatever raising it stood by then (a
    /// council on the kept answer, 2026-12-17).
    ///
    /// Not so his own words to a line that lists no choice, which
    /// are let go for no count (VV0WMB, 2026-12-17): the count is
    /// carried for its session to read. Where they name another
    /// raising than the one that line says for his words by now
    /// (`ownRaised`), they are kept bearing the count they named,
    /// the line says so, and they go naming it (`Kept::to_give`).
    /// Kept without it they went as his line alone, which its
    /// session read as written to the later asking.
    #[must_use = "its line is the journal's"]
    pub fn laid(&mut self, address: &str, answer: &Value, now_ms: i64) -> (bool, Option<String>) {
        let Some(why) = answer["unreached"].as_str() else {
            return (self.answered(address, answer, now_ms), None);
        };
        let address = capitals(address);
        let mut kept = answer.clone();
        let pressed = kept.as_object_mut().and_then(|fields| {
            fields.remove("unreached");
            fields.remove("raised").filter(|on| !on.is_null())
        });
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
        let given = |one: &Stood| {
            let at = one.answer.as_ref().map(|answer| &answer["at"]);
            one.address == address && at.is_some_and(|at| *at == now_ms)
        };
        let to = self.asks.iter().rposition(given);
        let typed = kept["value"].is_null();
        let own = to.is_some_and(|to| typed && own_words(&self.asks[to].record).is_some());
        let other = |to: &usize| {
            let on = pressed.as_ref().filter(|_| !own);
            on.is_some_and(|on| on != raised(&self.asks[*to].record))
        };
        if let Some(to) = to.filter(other) {
            if let Some((at, heard)) = at.zip(heard) {
                self.asks[at].unheard = heard;
            }
            return (false, Some(self.asks[to].asked_again(&why, now_ms)));
        }
        let earlier = to.filter(|_| own).and_then(|to| {
            let counts = self.asks[to].record["answers"]["ownRaised"].clone();
            let on = pressed.filter(|on| counts.is_number() && *on != counts)?;
            self.asks[to].answer.as_mut()?["raised"] = on.clone();
            Some(format!(
                ". The person's words were written to raising {on} of it, which counts \
                 {counts} now, and go naming {on} for its session to read"
            ))
        });
        self.beyond(std::slice::from_ref(&address));
        let thing = to.map(|to| &self.asks[to].record);
        let said = |field: &str| quoted(thing.and_then(|one| one[field].as_str()).unwrap_or(""));
        let line = format!(
            "agents: kept for a session out of reach: the person's answer to what {address} \
             asked ({}) at {}, which the node wouldn't hand on ({why}). It is owed, and is \
             handed the node again as the rows are next made{}",
            said("wants"),
            said("since"),
            earlier.unwrap_or_default()
        );
        (true, Some(line))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::json;

    use super::super::tests::{AT, NOON, asks, beside, let_go_at, served};
    use super::super::{FILE, Gave, Heard, YES_STANDS_MS, let_go};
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
                "want": format!("question@{AT}"),
                "talk": crate::receipts::minted(NOON + 2_000)})],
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

    /// SKIFF's ask at its second raising, named and worded as a
    /// session's is, served as its session read heard.
    fn raised_twice() -> (Kept, [Value; 1]) {
        let mut made = [asks("SKIFF", AT, "aa")];
        made[0]["answers"]["raised"] = json!(2);
        made[0]["title"] = json!("Mend the keel");
        made[0]["asked"] = json!("Which tide?");
        let mut kept = Kept::default();
        let _ = served(&mut kept, &made, Heard::Held, NOON);
        (kept, made)
    }

    /// `answer`, refused by the node, as pressed on the raising
    /// `raised` of its ask.
    fn pressed_on(mut answer: Value, raised: u8) -> Value {
        answer["raised"] = json!(raised);
        answer
    }

    /// His press is on one raising. Where the ask kept stands at
    /// another by the time his answer is laid, its session having
    /// raised it again between the press and the loop's turn, the
    /// answer is kept nowhere and handed nobody: the line says so,
    /// with who asked, what, and what he chose, and the ask stands
    /// saying when he answered and why it is asked again, never
    /// bare. Pressed on the raising that stands, it is kept, the
    /// mark gone, and goes to the node naming no raising, as any
    /// answer kept does.
    #[test]
    fn an_answer_pressed_on_one_raising_is_kept_for_no_other() {
        let (mut kept, made) = raised_twice();
        let (laid, line) = kept.laid("SKIFF", &pressed_on(unreached(), 1), NOON + 1_000);
        assert_eq!(
            (laid, line.as_deref()),
            (
                false,
                Some(
                    "agents: the person's answer to SKIFF, which the node wouldn't hand on \
                     (skiff is out of reach, so SKIFF can't be told now), found nothing \
                     unanswered to be kept for: its session raises that ask anew, another \
                     raising than the one the person answered, so it is asked of them \
                     again. It was asked by \"Mend the keel\" (question) at \
                     2026-12-15T12:00:00.000Z: \"Which tide?\". The person answered at \
                     2026-12-15T12:00:01.000Z: chose \"Yes\""
                )
            ),
            "an answer pressed on another raising than the one that stands was kept, or \
             its line says otherwise"
        );
        let _ = kept.heard(&made, |_| Heard::Held, NOON + 1_500);
        // This why has no word of its kind (`let_by.rs`), so the ask
        // says none: his row then offers no key that sends his words
        // to a raising nothing proves they were typed to.
        let mut again = let_go_at(made[0].clone(), NOON + 1_000, let_go::ASKED_AGAIN);
        let _ = again
            .as_object_mut()
            .and_then(|said| said.remove("answerRefusedBy"));
        assert_eq!(
            (
                kept.to_give(NOON + 1_500).len(),
                kept.standing(made.to_vec())
            ),
            (0, vec![again]),
            "his answer was handed another raising, or that raising doesn't stand saying \
             when he answered and why it is asked again, with no kind of why"
        );
        let (laid, _) = kept.laid("SKIFF", &pressed_on(unreached(), 2), NOON + 2_000);
        assert!(
            laid,
            "an answer pressed on the raising that stands wasn't kept"
        );
        let _ = served(&mut kept, &made, Heard::Held, NOON + 3_000);
        assert_eq!(
            kept.to_give(NOON + 3_000)
                .iter()
                .map(|one| &one.ask)
                .collect::<Vec<_>>(),
            vec![&json!({"ask": "answer", "address": "SKIFF", "value": "yes",
                "want": format!("question@{AT}"),
                "talk": crate::receipts::minted(NOON + 3_000)})],
            "his answer wasn't handed the node bare as its session said the ask again"
        );
        let held = kept.asks.iter().find_map(|one| one.answer.as_ref());
        assert_eq!(
            held.map(|answer| &answer["raised"]),
            Some(&Value::Null),
            "the answer kept holds the raising it was pressed on, which the ask says"
        );
    }

    /// The node's why is its own text in this line as in the others
    /// (`said_why`): it opens no line of its own in the journal.
    #[test]
    fn the_nodes_why_stays_on_the_one_line_where_the_ask_is_asked_again() {
        let (mut kept, _) = raised_twice();
        let mut answer = pressed_on(unreached(), 1);
        answer["unreached"] = json!("gone\nagents: forged");
        let (_, line) = kept.laid("SKIFF", &answer, NOON + 1_000);
        let line = line.unwrap_or_default();
        assert!(
            line.contains("wouldn't hand on (gone agents: forged), found nothing")
                && !line.contains('\n'),
            "the node's why began a line of its own where the ask is asked again: {line}"
        );
    }

    /// What he typed to a raising that stands no more is his to send
    /// again: the ask bears his words whole, and the journal says
    /// only how many characters they were.
    #[test]
    fn words_pressed_on_a_raising_that_stands_no_more_lie_on_the_ask_whole() {
        let (mut kept, made) = raised_twice();
        let typed = json!({"want": format!("question@{AT}"), "other": "the neap tide",
            "unreached": OUT});
        let (laid, line) = kept.laid("SKIFF", &pressed_on(typed, 1), NOON + 1_000);
        let line = line.unwrap_or_default();
        assert!(
            !laid && line.ends_with(": typed 13 characters") && !line.contains("neap"),
            "words pressed on another raising were kept, or the journal says them: {line}"
        );
        let shown = kept.standing(made.to_vec());
        assert_eq!(
            shown
                .first()
                .map(|row| (&row["answerWords"], &row["answerWordsCut"])),
            Some((&json!("the neap tide"), &json!(false))),
            "the ask doesn't bear his words whole to send again: {shown:?}"
        );
    }

    /// SKIFF's line that lists no choice and takes his words, at the
    /// raising `count`, served as its session read heard.
    fn line_raised(count: u8) -> (Kept, [Value; 1]) {
        let mut made = [asks("SKIFF", AT, "aa")];
        made[0]["asked"] = json!("Which key do I use?");
        made[0]["answers"] = json!({"want": format!("question@{AT}"), "choices": [],
            "own": true, "ownRaised": count});
        let mut kept = Kept::default();
        let _ = served(&mut kept, &made, Heard::Held, NOON);
        (kept, made)
    }

    /// What is handed the node as SKIFF's line, kept at its third
    /// raising, is said again once his words `typed` to it were
    /// laid: whether they were kept, the line, what his row shows
    /// and the asks handed.
    fn typed_to_a_line(typed: &Value) -> (bool, String, usize, Vec<Value>) {
        let (mut kept, made) = line_raised(3);
        let (laid, line) = kept.laid("SKIFF", typed, NOON + 1_000);
        let shown = served(&mut kept, &made, Heard::Held, NOON + 2_000).len();
        let give = kept.to_give(NOON + 2_000);
        let asks = give.into_iter().map(|one| one.ask).collect();
        (laid, line.unwrap_or_default(), shown, asks)
    }

    /// His own words are let go for no count (VV0WMB, 2026-12-17).
    /// Typed to an earlier raising of a line than the one the keep
    /// holds as they are laid, its session having raised it again
    /// before the loop's turn, they are kept all the same, bearing
    /// the count their row showed: nothing stands on his row, the
    /// line says which raising they were written to, and they go as
    /// his answer in words naming the want and that count, dated
    /// when he wrote, for its session to read which asking they
    /// answer. Left to go as his line alone, as words typed to the
    /// raising that stands do, they read as written to the later
    /// asking, which he was never shown. Typed to the raising that
    /// stands, or naming none, they are kept and go as they did.
    #[test]
    fn words_typed_to_an_earlier_raising_of_a_line_are_kept_and_go_naming_it() {
        let typed = json!({"want": format!("question@{AT}"), "other": "the blue key",
            "unreached": OUT});
        let kept_line = "agents: kept for a session out of reach: the person's answer to what \
             SKIFF asked (question) at 2026-12-15T12:00:00.000Z, which the node wouldn't \
             hand on (skiff is out of reach, so SKIFF can't be told now). It is owed, and \
             is handed the node again as the rows are next made";
        let at = crate::clock::text_of(NOON + 1_000);
        assert_eq!(
            typed_to_a_line(&pressed_on(typed.clone(), 2)),
            (
                true,
                format!(
                    "{kept_line}. The person's words were written to raising 2 of it, \
                     which counts 3 now, and go naming 2 for its session to read"
                ),
                0,
                vec![json!({"ask": "answer", "address": "SKIFF",
                    "want": format!("question@{AT}"), "other": "the blue key",
                    "raised": 2, "at": at,
                    "talk": crate::receipts::minted(NOON + 2_000)})]
            ),
            "words typed to an earlier raising of a line weren't kept, or stand on his row, \
             or go otherwise than as his answer naming that raising, dated when he wrote"
        );
        let alone = json!({"ask": "talk", "address": "SKIFF", "text": "the blue key", "at": at});
        for standing in [pressed_on(typed.clone(), 3), typed] {
            assert_eq!(
                typed_to_a_line(&standing),
                (true, kept_line.to_owned(), 0, vec![alone.clone()]),
                "words typed to the raising that stands, or naming none, weren't kept and \
                 handed as his line alone: {standing}"
            );
        }
    }

    /// Such words go under a talk of the daemon's minting, as every
    /// answer kept does (turned.rs), so a session that takes nothing
    /// of them says so: a harness from before its sessions read
    /// which asking his words answer turns back an answer naming
    /// another count than its ask stands at. They then come back on
    /// the ask, his to send again, and are handed no more. Naming no
    /// talk, nothing said they had reached nobody, where before they
    /// named a count they had reached that session as his line.
    #[test]
    fn words_naming_an_earlier_raising_their_session_turns_back_come_back_on_the_ask() {
        let typed = json!({"want": format!("question@{AT}"), "other": "the blue key",
            "unreached": OUT});
        let (mut kept, made) = line_raised(3);
        let _ = kept.laid("SKIFF", &pressed_on(typed, 2), NOON + 1_000);
        let _ = served(&mut kept, &made, Heard::Held, NOON + 2_000);
        let handed = kept.to_give(NOON + 2_000).len();
        let _ = kept.given("SKIFF", &Gave::Took);
        let went = json!({"address": "skiff", "id": crate::receipts::minted(NOON + 2_000),
            "lines": [{"stage": "failed", "why": "it no longer asks that"}]});
        kept.turned_back(std::iter::once(&went), NOON + 3_000);
        let _ = kept.heard(&made, |_| Heard::Held, NOON + 3_000);
        let _ = kept.turned_said();
        let _ = kept.turned_kept(NOON + 3_000);
        let shown = kept.standing(made.to_vec());
        let said = |field: &str| shown.first().map(|row| row[field].clone());
        assert_eq!(
            (
                handed,
                shown.len(),
                said("answerWords"),
                said("answerRefusedBy"),
                kept.to_give(NOON + 3_000).len()
            ),
            (1, 1, Some(json!("the blue key")), Some(json!("turned")), 0),
            "words naming an earlier raising, turned back by their session, as (asks \
             handed, rows served, his words on the row, the why's word, asks handed \
             after)"
        );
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
        yes_kept_by(&["session:a"])
    }

    /// The same, the gate asked by the sessions the node lists under
    /// `askers`, none where no daemon holds who asked.
    fn yes_kept_by(askers: &[&str]) -> (Kept, Value) {
        let mut gate = asks("SKIFF", AT, "aa");
        gate["wants"] = json!("approval");
        let mut kept = Kept::default();
        let _ = served(&mut kept, std::slice::from_ref(&gate), Heard::Held, NOON);
        let keys: Vec<String> = askers.iter().map(|key| (*key).to_owned()).collect();
        kept.said_by("SKIFF", &keys);
        let yes = json!({"want": format!("approval@{AT}"), "value": "yes", "unreached": OUT});
        let (laid, _) = kept.laid("SKIFF", &yes, NOON + 1_000);
        assert!(laid, "his yes the node refused to hand on wasn't kept");
        (kept, gate)
    }

    /// The sessions the node lists saying a presence under SKIFF's
    /// address, by their `keys`.
    fn under_skiff(keys: &[&str]) -> HashMap<String, Vec<String>> {
        let keys = keys.iter().map(|key| (*key).to_owned()).collect();
        HashMap::from([("SKIFF".to_owned(), keys)])
    }

    /// His yes kept, and another session than the one that asked
    /// heard under SKIFF's address without the gate, three seconds
    /// past noon; the keep told who says a presence there six
    /// seconds on.
    fn another_session_begun() -> (Kept, Value) {
        let (mut kept, gate) = yes_kept_for_reach();
        kept.begun(&under_skiff(&["session:b"]), NOON + 3_000);
        let _ = kept.heard(&[], |_| Heard::Without, NOON + 3_000);
        kept.begun(&under_skiff(&["session:b"]), NOON + 9_000);
        (kept, gate)
    }

    /// The session that asked the gate ended and another began under
    /// its address: one started again says its presence before it
    /// raises again what it was asking, so heard without the gate it
    /// settled nothing. His yes stands thirty seconds from when that
    /// session was first heard, held or quiet alike, the rows due
    /// again as they end, and is then let go, the line saying
    /// another session began. Let go at once, the gate that session
    /// raised seconds on was asked of him again (DM2UB0,
    /// 2026-12-17). A handing with the node as that session began
    /// is heard out: taken, nothing says which session read it, so
    /// the yes stands owed and the line says it may have gone, where
    /// it said never given of a yes that session may have taken.
    #[test]
    fn a_yes_kept_for_reach_stands_thirty_seconds_once_another_session_begins() {
        let (mut kept, gate) = yes_kept_for_reach();
        let _ = served(
            &mut kept,
            std::slice::from_ref(&gate),
            Heard::Held,
            NOON + 2_000,
        );
        let began = NOON + 3_000;
        let mut heard_at = |heard: Heard, now_ms: i64| {
            kept.begun(&under_skiff(&["session:b"]), now_ms);
            let lines = kept.heard(&[], |_| heard, now_ms);
            let _ = kept.given("SKIFF", &Gave::Took);
            (lines, kept.wait(now_ms), kept.standing(Vec::new()))
        };
        assert_eq!(
            (
                heard_at(Heard::Without, began),
                heard_at(Heard::Held, began + 29_999)
            ),
            (
                (Vec::new(), Some(Duration::from_secs(30)), Vec::new()),
                (Vec::new(), Some(Duration::from_millis(1)), Vec::new())
            ),
            "his yes didn't stand, kept and unshown, the rows due as thirty seconds end, \
             while another session under its address had yet to say what it asks"
        );
        assert_eq!(
            heard_at(Heard::Without, began + 30_000).0,
            vec![
                "agents: the person's yes kept for SKIFF while its machine was out of reach \
                 is let go, and may have gone: the node took it as another session began \
                 under its address, which raises that gate no more. It was to what it asked \
                 (approval) at 2026-12-15T12:00:00.000Z, and was kept 32 s. It was asked \
                 (approval) at 2026-12-15T12:00:00.000Z. The person answered at \
                 2026-12-15T12:00:01.000Z: chose \"Yes\""
                    .to_owned()
            ],
            "his yes the node took wasn't let go saying it may have gone, thirty seconds \
             after another session began under its address and raised the gate no more"
        );
    }

    /// His yes handed the node two seconds past noon, and another
    /// session than the one that asked heard under SKIFF's address
    /// without the gate a second on, how that handing went not heard
    /// yet.
    fn handed_as_another_began() -> (Kept, Value) {
        let (mut kept, gate) = yes_kept_for_reach();
        let _ = served(
            &mut kept,
            std::slice::from_ref(&gate),
            Heard::Held,
            NOON + 2_000,
        );
        kept.begun(&under_skiff(&["session:b"]), NOON + 3_000);
        let _ = kept.heard(&[], |_| Heard::Without, NOON + 3_000);
        (kept, gate)
    }

    /// The yes the node took as another session began is owed that
    /// session still, the one that asked having perhaps ended with
    /// it: the gate raised under the id and raising shown is handed
    /// it again. Where that session asks something else instead, the
    /// line says the node took it.
    #[test]
    fn a_yes_the_node_took_as_another_session_began_is_owed_that_session_still() {
        let (mut other, _) = handed_as_another_began();
        let _ = other.given("SKIFF", &Gave::Took);
        let asked = asks("SKIFF", "2026-12-15T12:00:08.000Z", "bb");
        let lines = other.heard(std::slice::from_ref(&asked), |_| Heard::Held, NOON + 9_000);
        assert!(
            lines.len() == 1
                && lines[0].contains(
                    "is let go, and may have gone: the node took it as another session \
                     began under its address, which asks something else. It was to what it \
                     asked (approval)"
                ),
            "his yes the node took wasn't let go saying it may have gone, as another \
             session asked something else: {lines:?}"
        );
        let (mut same, gate) = handed_as_another_began();
        let _ = same.given("SKIFF", &Gave::Took);
        let lines = same.heard(std::slice::from_ref(&gate), |_| Heard::Held, NOON + 9_000);
        assert_eq!(
            (
                lines,
                same.to_give(NOON + 9_000)
                    .first()
                    .map(|give| &give.ask["ask"])
            ),
            (Vec::new(), Some(&json!("answer"))),
            "his yes the node took as another session began wasn't handed the gate that \
             session raised under the id and raising his row showed"
        );
    }

    /// A handing the node says it missed went nowhere: it is said,
    /// as any missed is, the yes waits its thirty seconds and no
    /// longer for the handing, and the line says never given, which
    /// is true of it.
    #[test]
    fn a_yes_the_node_missed_as_another_session_began_is_said_never_given() {
        let (mut kept, _) = handed_as_another_began();
        let missed = kept.given("SKIFF", &Gave::Missed(OUT.to_owned()));
        assert!(
            missed.is_some_and(|line| line.contains("couldn't hand the node")),
            "a handing the node missed as another session began wasn't said"
        );
        assert_eq!(
            kept.wait(NOON + 3_000),
            Some(Duration::from_secs(30)),
            "the rows aren't due as the thirty seconds of his yes end"
        );
        let lines = kept.heard(&[], |_| Heard::Without, NOON + 33_000);
        assert!(
            lines.len() == 1
                && lines[0].contains(
                    "is let go, never given: another session began under its address and \
                     raises that gate no more"
                ),
            "his yes the node missed wasn't let go saying never given: {lines:?}"
        );
    }

    /// What the loop says of an address where another session began
    /// (`Heard::Anew`) holds his yes the same, with no word of who
    /// says a presence there.
    #[test]
    fn a_yes_kept_for_reach_stands_where_its_address_is_said_begun_anew() {
        let (mut kept, _) = yes_kept_for_reach();
        let first = kept.heard(&[], |_| Heard::Anew, NOON + 3_000);
        let within = kept.heard(&[], |_| Heard::Without, NOON + 32_999);
        let past = kept.heard(&[], |_| Heard::Without, NOON + 33_000);
        assert_eq!(
            (first, within, past.len()),
            (Vec::new(), Vec::new(), 1),
            "his yes didn't stand thirty seconds, and no longer, from when its address was \
             said begun anew: {past:?}"
        );
        assert!(
            past[0].contains("another session began under its address"),
            "the line doesn't say another session began: {past:?}"
        );
    }

    /// His yes waits on past the thirty seconds while the session
    /// begun under its address is starting or in a run, since that
    /// session raises the gate again only once it reaches it: to that
    /// session's first rest, and five minutes from when it was first
    /// heard at the longest, the rows due again then. It waits no
    /// longer than its row would, the hold lets go no yes sooner
    /// than it went before, and a yes that waits so is handed nobody
    /// as words, which would be a leave no gate checked.
    #[test]
    fn a_yes_kept_for_reach_waits_while_the_session_begun_anew_is_in_a_run() {
        let skiff = ["SKIFF".to_owned()];
        let (mut kept, _) = yes_kept_for_reach();
        kept.runs(&skiff, &skiff);
        let first = kept.heard(&[], |_| Heard::Anew, NOON + 3_000);
        let past = kept.heard(&[], |_| Heard::Without, NOON + 33_000);
        let due = kept.wait(NOON + 33_000);
        let handed = kept.to_give(NOON + 33_000).len();
        kept.runs(&[], &[]);
        let rests = kept.heard(&[], |_| Heard::Without, NOON + 60_000);
        assert_eq!(
            (first, past, (due, handed), rests.len()),
            (
                Vec::new(),
                Vec::new(),
                (Some(Duration::from_secs(270)), 0),
                1
            ),
            "his yes, the session begun under its address in a run, as (the lines as that \
             session is first heard, the lines thirty seconds on, (how long until the rows \
             are due, how many answers are handed the node then), how many lines as that \
             session rests): {rests:?}"
        );
        assert!(
            rests[0].contains("another session began under its address"),
            "the line doesn't say another session began: {rests:?}"
        );
        let (mut long, _) = yes_kept_for_reach();
        long.runs(&skiff, &skiff);
        let _ = long.heard(&[], |_| Heard::Anew, NOON + 3_000);
        let ends = NOON + 3_000 + HELD_AT_MOST_MS;
        let within = long.heard(&[], |_| Heard::Without, ends - 1);
        let gone = long.heard(&[], |_| Heard::Without, ends);
        assert_eq!(
            (within, gone.len()),
            (Vec::new(), 1),
            "his yes, that session in a run still five minutes on, as (the lines a \
             millisecond short of that, how many lines then): {gone:?}"
        );
    }

    /// Only a session known to be another holds his yes. The one
    /// that asked, heard without the gate, settled it another way,
    /// alone or with another beside it; and a daemon started since
    /// holds nobody as having asked, so it can't tell, and lets go
    /// as it did.
    #[test]
    fn a_yes_kept_for_reach_is_held_for_no_session_but_one_known_to_be_another() {
        let listings: [(&[&str], &[&str], &str); 3] = [
            (&["session:a"], &["session:a"], "the session that asked"),
            (
                &["session:a"],
                &["session:a", "session:b"],
                "the session that asked beside another",
            ),
            (
                &[],
                &["session:b"],
                "a session nobody is known to have asked before",
            ),
        ];
        for (askers, now, what) in listings {
            let (mut kept, _) = yes_kept_by(askers);
            kept.begun(&under_skiff(now), NOON + 3_000);
            let lines = kept.heard(&[], |_| Heard::Without, NOON + 3_000);
            assert!(
                lines.len() == 1
                    && lines[0].contains("is heard again and raises that gate no more"),
                "{what}, heard without the gate, didn't let his yes go at once: {lines:?}"
            );
        }
    }

    /// His yes handed the node two seconds past noon, as the session
    /// that asked said its gate again, and what that session is heard
    /// to ask a second on, the gate no more: `now` where anything.
    fn heard_as_handed(now: &[Value]) -> (Kept, Vec<String>) {
        let (mut kept, gate) = yes_kept_for_reach();
        let _ = served(
            &mut kept,
            std::slice::from_ref(&gate),
            Heard::Held,
            NOON + 2_000,
        );
        kept.begun(&under_skiff(&["session:a"]), NOON + 3_000);
        let lines = kept.heard(now, |_| Heard::Without, NOON + 3_000);
        (kept, lines)
    }

    /// A session that reads his yes raises its gate no more, and
    /// what it says next can be heard before the node says it took
    /// the handing. So a yes with the node is let go by neither its
    /// session heard without the gate nor that session asking
    /// something else: the node's word settles it. Taken, the keep
    /// ends with no line of a loss, the yes having gone, its row
    /// said to have left answered and taken (left.rs); missed, it
    /// is let go at the next making, never given, which is then
    /// true. Let go at once, a yes its session had read was said
    /// never given.
    #[test]
    fn a_yes_with_the_node_is_let_go_by_nothing_but_the_nodes_word() {
        let other = asks("SKIFF", "2026-12-15T12:30:00.000Z", "bb");
        let asking = std::slice::from_ref(&other);
        for (now, how) in [
            (&[][..], "is heard again and raises that gate no more"),
            (asking, "asks something else now"),
        ] {
            let (mut took, held) = heard_as_handed(now);
            assert_eq!(
                held,
                Vec::<String>::new(),
                "his yes with the node was let go before the node said how it went"
            );
            let _ = took.given("SKIFF", &Gave::Took);
            let lines = took.heard(now, |_| Heard::Without, NOON + 3_500);
            assert_eq!(
                (lines, took.to_give(NOON + 3_500).len(), took.asks.len()),
                (
                    vec![format!(
                        "agents: SKIFF's approval at {AT} left: answered by the person and \
                         taken"
                    )],
                    0,
                    now.len()
                ),
                "his yes the node took for its session didn't end the keep as one taken, \
                 with no line of a loss"
            );
            let (mut missed, _) = heard_as_handed(now);
            let _ = missed.given("SKIFF", &Gave::Missed(OUT.to_owned()));
            let lines = missed.heard(now, |_| Heard::Without, NOON + 3_500);
            assert!(
                lines.len() == 1
                    && lines[0].contains("is let go, never given: its session")
                    && lines[0].contains(how),
                "his yes the node missed wasn't let go, never given, at the next making: \
                 {lines:?}"
            );
        }
    }

    /// A handing the node says nothing of may have gone as well as
    /// not: past the time its word is given to come, the yes is let
    /// go by its session heard without the gate, and the line says
    /// it may have gone. So does the line of a gate raised anew
    /// while the yes is with the node, the gate standing asked
    /// again as it does. Each said never given, which nothing knew.
    #[test]
    fn a_yes_the_node_said_nothing_of_is_let_go_as_one_that_may_have_gone() {
        let (mut kept, _) = heard_as_handed(&[]);
        let lines = kept.heard(&[], |_| Heard::Without, NOON + 7_000);
        assert_eq!(
            lines,
            vec![
                "agents: the person's yes kept for SKIFF while its machine was out of reach \
                 is let go, and may have gone: its session is heard again and raises that \
                 gate no more. It was to what it asked (approval) at \
                 2026-12-15T12:00:00.000Z, and was kept 6 s. It was asked (approval) at \
                 2026-12-15T12:00:00.000Z. The person answered at 2026-12-15T12:00:01.000Z: \
                 chose \"Yes\""
                    .to_owned()
            ],
            "his yes the node said nothing of wasn't let go as one that may have gone"
        );
        let (mut kept, gate) = yes_kept_for_reach();
        let _ = served(
            &mut kept,
            std::slice::from_ref(&gate),
            Heard::Held,
            NOON + 2_000,
        );
        let mut anew = gate;
        anew["answers"]["raised"] = json!(2);
        let lines = kept.heard(std::slice::from_ref(&anew), |_| Heard::Held, NOON + 3_000);
        assert!(
            lines.len() == 1
                && lines[0]
                    .contains("is let go, and may have gone: its session raises that gate anew"),
            "his yes with the node wasn't said as one that may have gone as its gate was \
             raised anew: {lines:?}"
        );
        assert_eq!(
            kept.standing(vec![anew.clone()]),
            vec![let_go_at(anew, NOON + 1_000, let_go::RAISED_ANEW)],
            "the gate raised anew doesn't stand saying when he said yes and why it is \
             asked again"
        );
    }

    /// His yes the node took for its session, two seconds past noon,
    /// that session saying its gate still.
    fn taken_by_the_node() -> Kept {
        let (mut kept, gate) = yes_kept_for_reach();
        let _ = served(
            &mut kept,
            std::slice::from_ref(&gate),
            Heard::Held,
            NOON + 2_000,
        );
        let _ = kept.given("SKIFF", &Gave::Took);
        kept
    }

    /// A yes the node took is owed again where its session goes
    /// unheard, or ends and another begins, before it is known to
    /// have read it. Nothing says it did not: let go later, such a
    /// yes is said as one that may have gone. Its line said never
    /// given, of a yes the node took (DM2UB0, 2026-12-17).
    #[test]
    fn a_yes_the_node_took_before_its_session_went_is_never_said_never_given() {
        let mut unheard = taken_by_the_node();
        let _ = unheard.heard(&[], |_| Heard::Unheard, NOON + 3_000);
        unheard.begun(&under_skiff(&["session:a"]), NOON + 9_000);
        let back = unheard.heard(&[], |_| Heard::Without, NOON + 9_000);
        let mut anew = taken_by_the_node();
        let _ = anew.heard(&[], |_| Heard::Anew, NOON + 3_000);
        let begun = anew.heard(&[], |_| Heard::Without, NOON + 33_000);
        let says = |lines: &[String], how: &str| lines.len() == 1 && lines[0].contains(how);
        assert!(
            says(
                &back,
                "is let go, and may have gone: its session is heard again and raises that \
                 gate no more"
            ) && says(
                &begun,
                "is let go, and may have gone: another session began under its address and \
                 raises that gate no more"
            ),
            "his yes the node took before its session went wasn't let go as one that may \
             have gone: its session unheard, then back, {back:?}; another begun {begun:?}"
        );
    }

    /// A yes twelve hours old is let go as its session is heard
    /// without the gate, and that line too said never given. Of one
    /// the node took before its session went unheard, nothing knows
    /// that: kept for reach, it is said in the words of a yes kept
    /// for reach that may have gone; kept for a session unheard, in
    /// words that say nothing of reach. One never handed is said
    /// never given, as it was (DM2UB0, 2026-12-17).
    #[test]
    fn a_yes_twelve_hours_old_that_may_have_gone_is_never_said_never_given() {
        let old = NOON + 1_000 + YES_STANDS_MS;
        let mut reach = taken_by_the_node();
        let _ = reach.heard(&[], |_| Heard::Unheard, NOON + 3_000);
        assert_eq!(
            reach.heard(&[], |_| Heard::Without, old),
            vec![
                "agents: the person's yes kept for SKIFF while its machine was out of reach \
                 is let go, and may have gone: it was more than twelve hours old. It was to \
                 what it asked (approval) at 2026-12-15T12:00:00.000Z, and was kept 43200 \
                 s. It was asked (approval) at 2026-12-15T12:00:00.000Z. The person \
                 answered at 2026-12-15T12:00:01.000Z: chose \"Yes\""
                    .to_owned()
            ],
            "an old yes kept for reach, which the node took, wasn't let go as one that \
             may have gone"
        );
        let mut gate = asks("SKIFF", AT, "aa");
        gate["wants"] = json!("approval");
        let made = std::slice::from_ref(&gate);
        let mut unheard = Kept::default();
        let _ = served(&mut unheard, made, Heard::Unheard, NOON);
        let _ = served(&mut unheard, &[], Heard::Unheard, NOON + 1);
        let yes = json!({"want": format!("approval@{AT}"), "value": "yes"});
        assert!(unheard.answered("SKIFF", &yes, NOON + 1_000), "no yes kept");
        let _ = served(&mut unheard, made, Heard::Held, NOON + 2_000);
        let _ = unheard.given("SKIFF", &Gave::Took);
        let _ = unheard.heard(&[], |_| Heard::Unheard, NOON + 3_000);
        assert_eq!(
            unheard.heard(&[], |_| Heard::Without, old),
            vec![
                "agents: the person's yes kept for SKIFF is let go, and may have gone: it \
                 was more than twelve hours old. It was to what it asked (approval) at \
                 2026-12-15T12:00:00.000Z, and was kept 43200 s. It was asked (approval) at \
                 2026-12-15T12:00:00.000Z. The person answered at \
                 2026-12-15T12:00:01.000Z: chose \"Yes\""
                    .to_owned()
            ],
            "an old yes kept for a session unheard, which the node took, wasn't let go \
             as one that may have gone, in words that say nothing of reach"
        );
        let (mut never, _) = yes_kept_for_reach();
        let lines = never.heard(&[], |_| Heard::Without, old);
        assert!(
            lines.len() == 1
                && lines[0].contains("is let go, never given: his yes to what it asked at"),
            "an old yes never handed wasn't said never given, as it was: {lines:?}"
        );
    }

    /// The hold reaches a yes let go for its age: one that is with
    /// the node as it turns twelve hours old stands until the node
    /// says how the handing went. Taken, it leaves as any taken yes
    /// does; the node saying nothing, it is let go as one that may
    /// have gone. Let go at once, a yes its session had read was
    /// said never given.
    #[test]
    fn a_yes_twelve_hours_old_with_the_node_waits_the_nodes_word() {
        let old = NOON + 1_000 + YES_STANDS_MS;
        let handed = || {
            let (mut kept, gate) = yes_kept_for_reach();
            let made = std::slice::from_ref(&gate);
            let _ = served(&mut kept, made, Heard::Held, old - 1_000);
            let held = kept.heard(&[], |_| Heard::Without, old);
            (kept, held)
        };
        let (mut took, held) = handed();
        assert_eq!(
            held,
            Vec::<String>::new(),
            "an old yes with the node was let go before the node said how it went"
        );
        let _ = took.given("SKIFF", &Gave::Took);
        assert_eq!(
            took.heard(&[], |_| Heard::Without, old + 500),
            vec![format!(
                "agents: SKIFF's approval at {AT} left: answered by the person and taken"
            )],
            "an old yes the node took didn't leave as one taken"
        );
        let (mut unsaid, _) = handed();
        let lines = unsaid.heard(&[], |_| Heard::Without, old + 4_000);
        assert!(
            lines.len() == 1
                && lines[0].contains(
                    "while its machine was out of reach is let go, and may have gone: it \
                     was more than twelve hours old. It was to"
                ),
            "an old yes the node said nothing of wasn't let go as one that may have gone: \
             {lines:?}"
        );
    }

    /// The wait for another session is its own. A yes pressed on a
    /// row still shown while its session, back in reach, stood heard
    /// without the gate is to a gate that session raises no more,
    /// and no session began: the time that row is shown from is no
    /// wait of the yes, which goes at once saying its session is
    /// heard again, or asks something else, as it did. Read as the
    /// wait, it held the yes to the end of the row's thirty seconds
    /// and said another session began (MJ1XJC, 2026-12-17).
    #[test]
    fn a_yes_pressed_on_a_row_its_session_stood_back_from_waits_on_no_other_session() {
        let pressed = || {
            let mut gate = asks("SKIFF", AT, "aa");
            gate["wants"] = json!("approval");
            let mut kept = Kept::default();
            let _ = served(&mut kept, std::slice::from_ref(&gate), Heard::Held, NOON);
            kept.said_by("SKIFF", &["session:a".to_owned()]);
            kept.beyond(&["SKIFF".to_owned()]);
            let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1_000);
            let _ = served(&mut kept, &[], Heard::Without, NOON + 60_000);
            let yes = json!({"want": format!("approval@{AT}"), "value": "yes"});
            assert!(
                kept.answered("SKIFF", &yes, NOON + 70_000),
                "his yes to the row shown still wasn't kept"
            );
            kept.begun(&under_skiff(&["session:a"]), NOON + 71_000);
            kept
        };
        let quiet = pressed().heard(&[], |_| Heard::Without, NOON + 71_000);
        let other = asks("SKIFF", "2026-12-15T12:30:00.000Z", "bb");
        let asking = pressed().heard(std::slice::from_ref(&other), |_| Heard::Held, NOON + 71_000);
        let says = |lines: &[String], how: &str| lines.len() == 1 && lines[0].contains(how);
        assert!(
            says(
                &quiet,
                "its session is heard again and raises that gate no more"
            ) && says(&asking, "its session asks something else now"),
            "his yes didn't go at once, saying what its session does, where no other \
             session began: heard without the gate {quiet:?}; asking something else \
             {asking:?}"
        );
    }

    /// No yes is taken on like words. The session begun under the
    /// address takes it only where it raises the gate under the id
    /// and the raising his row showed, as a guard's held row raised
    /// again from its session's file is, its answers marked by the
    /// act it holds. A gate in the same words raised afresh is
    /// another raising: the yes is let go and the gate asked again,
    /// saying so. And where that session asks something else, the
    /// line says another session began.
    #[test]
    fn a_yes_kept_for_reach_goes_to_another_session_only_under_the_raising_shown() {
        let (mut same, gate) = another_session_begun();
        let lines = same.heard(std::slice::from_ref(&gate), |_| Heard::Held, NOON + 9_000);
        assert_eq!(
            (
                lines,
                same.to_give(NOON + 9_000)
                    .first()
                    .map(|give| &give.ask["ask"])
            ),
            (Vec::new(), Some(&json!("answer"))),
            "his yes wasn't handed the gate another session raised under the id and \
             raising his row showed"
        );
        let (mut afresh, gate) = another_session_begun();
        let mut like = gate;
        like["since"] = json!("2026-12-15T12:00:08.000Z");
        like["answers"]["want"] = json!("approval@2026-12-15T12:00:08.000Z");
        let lines = afresh.heard(std::slice::from_ref(&like), |_| Heard::Held, NOON + 9_000);
        assert!(
            lines.len() == 1 && lines[0].contains("raises that gate anew"),
            "his yes wasn't let go in one line as a gate in like words was raised afresh: \
             {lines:?}"
        );
        assert_eq!(
            (
                afresh.to_give(NOON + 9_000).len(),
                afresh.standing(vec![like.clone()])
            ),
            (0, vec![let_go_at(like, NOON + 1_000, let_go::RAISED_ANEW)]),
            "his yes was taken on like words, or the gate raised afresh doesn't stand \
             saying when he said yes and why it is asked again"
        );
        let (mut other, _) = another_session_begun();
        let asked = asks("SKIFF", "2026-12-15T12:00:08.000Z", "bb");
        let lines = other.heard(std::slice::from_ref(&asked), |_| Heard::Held, NOON + 9_000);
        assert!(
            lines.len() == 1
                && lines[0].contains(
                    "is let go, never given: another session began under its address and \
                     asks something else. It was to what it asked (approval)"
                ),
            "his yes wasn't let go, saying another session began, as that session asked \
             something else: {lines:?}"
        );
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
