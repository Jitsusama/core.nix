//! When an ask of a session this machine only hears of first reached
//! this machine, said on its record for the bell.
//!
//! The node that tells of such a session (wants/relayed.rs) says the
//! ask it leads with and nothing it asks beside, so what it asks next
//! is heard of here only once the first has left, and bears the time
//! its session raised it, which may be hours before. The shell rings
//! for no ask that stood before it began, weighed by that time
//! (Sessions.qml), so a next ask raised before the shell's start and
//! heard of after it reached the person's list with no sound and no
//! line in the journal. A record of such a session says when its
//! raising first reached this machine (`reachedHere`), and the shell
//! weighs that in its place: the ask rings once, as the raising it is
//! (DM2UB0's ruling, 2026-12-18: «A next ask of a far session is a new
//! raising on his list whichever kind it is and however the first
//! left»).
//!
//! The time is kept in the ask's own record, which the file holds
//! whole (`Kept::write`), so a daemon that starts again says the time
//! the one before it did and the shell, which holds what it rang for
//! in memory alone, rings nothing again for an ask that reached here
//! before it began. A raising said again keeps its time; another
//! raising, or the ask worded anew, reached here as it was heard. A
//! raising kept by a daemon from before it said such a time is said to
//! have reached here as it was raised, which is how the bell weighed it
//! then: stamped as it was next heard, every such ask standing rang
//! once more at the update that brought this. An ask of a session
//! linked from here says none, and its own time is weighed as it was.

use serde_json::{Value, json};

use super::super::relayed;
use super::{Kept, Stood, address, same};
use crate::clock;

/// The word a record says when its raising first reached this machine
/// by.
pub const REACHED: &str = "reachedHere";

impl Stood {
    /// When the raising `made` is first reached this machine, where
    /// what is kept is that very raising: the time it says, else, kept
    /// from before a daemon said one, when its session raised it. What
    /// a record taken in its place says on; none for another raising.
    pub(super) fn reached_as(&self, made: &Value) -> Option<Value> {
        same(&self.record, made).then(|| {
            let said = self.record.get(REACHED);
            said.unwrap_or(&self.record["since"]).clone()
        })
    }

    /// Says on its record when its raising first reached this machine:
    /// `was`, the time the record it took the place of said for this
    /// very raising, else `now_ms`. Nothing for an ask of a session
    /// linked from here.
    pub(super) fn reaches(&mut self, was: Option<Value>, now_ms: i64) {
        if relayed::of(&self.record).is_some() {
            self.record[REACHED] = was.unwrap_or_else(|| json!(clock::text_of(now_ms)));
        }
    }
}

impl Kept {
    /// Says on `record`, one its session's presence makes now, when
    /// the raising it is first reached this machine, as the ask kept
    /// of that raising holds it. Nothing where none is kept, or it
    /// holds no such time.
    pub(super) fn says_reached(&self, record: &mut Value) {
        let at = address(record);
        let stood = |one: &&Stood| one.address == at && same(&one.record, record);
        let reached = self
            .asks
            .iter()
            .find(stood)
            .and_then(|one| one.record.get(REACHED));
        if let Some(reached) = reached {
            record[REACHED] = reached.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, asks, served};
    use super::super::{Heard, Kept};
    use super::REACHED;
    use crate::clock;

    /// The record of an ask SKIFF raised at `since` from kestrel, a
    /// machine this one only hears of, saying `sum`.
    fn afar(since: &str, sum: &str) -> Value {
        let mut record = asks("SKIFF", since, sum);
        record["relayedFrom"] = json!("kestrel");
        record
    }

    /// What the one record served says of when it reached here.
    fn reached(served: &[Value]) -> Value {
        assert_eq!(served.len(), 1, "one ask is served: {served:?}");
        served[0][REACHED].clone()
    }

    /// An ask from another machine says when it first reached this
    /// one, and says the same each time its session says it again; an
    /// ask of a session linked from here says no such time. Weighed by
    /// when its session raised it, an ask heard of late rang nothing.
    #[test]
    fn an_ask_from_another_machine_says_when_it_first_reached_here() {
        let mut kept = Kept::default();
        let first = served(&mut kept, &[afar(AT, "aa")], Heard::Without, NOON + 7_000);
        let again = served(&mut kept, &[afar(AT, "aa")], Heard::Without, NOON + 90_000);
        assert_eq!(
            (reached(&first), reached(&again)),
            (
                json!(clock::text_of(NOON + 7_000)),
                json!(clock::text_of(NOON + 7_000))
            ),
            "an ask from another machine doesn't say when it first reached here, or says \
             another time once said again"
        );
        let mut kept = Kept::default();
        let home = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        assert_eq!(
            reached(&home),
            Value::Null,
            "an ask of a session linked from here says when it reached here"
        );
    }

    /// What such a session asks next is a record of its own, reached
    /// here as it was heard and not as it was raised, and the first is
    /// kept no more: where its row stays listed with the next ask in
    /// place of the first, and where its row left the listing between
    /// them. So For You's row and its letter are made anew, and the
    /// bell weighs the next ask by when it came.
    #[test]
    fn what_it_asks_next_reached_here_as_it_was_heard_and_the_first_is_kept_no_more() {
        let raised = "2026-12-15T09:30:00.000Z";
        for unlisted_between in [false, true] {
            let mut kept = Kept::default();
            let _ = served(&mut kept, &[afar(AT, "aa")], Heard::Without, NOON);
            if unlisted_between {
                let _ = kept.heard(&[], |_| Heard::Unlisted, NOON + 1_000);
            }
            let mut next = afar(raised, "bb");
            next["wants"] = json!("blocked");
            next["known"] = json!(format!("SKIFF blocked@{raised} raised:1"));
            next["answers"]["want"] = json!(format!("blocked@{raised}"));
            let now = served(&mut kept, &[next], Heard::Without, NOON + 60_000);
            assert_eq!(
                (reached(&now), &now[0]["wants"], kept.asks.len()),
                (json!(clock::text_of(NOON + 60_000)), &json!("blocked"), 1),
                "row unlisted between {unlisted_between}: the next ask of a session on \
                 another machine isn't the one ask kept, reached here as it was heard"
            );
        }
    }

    /// Another raising of the same ask reached here as it was heard:
    /// it is asked of the person anew.
    #[test]
    fn another_raising_of_it_reached_here_anew() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[afar(AT, "aa")], Heard::Without, NOON);
        let mut anew = afar(AT, "aa");
        anew["answers"]["raised"] = json!(2);
        let now = served(&mut kept, &[anew], Heard::Without, NOON + 60_000);
        assert_eq!(
            reached(&now),
            json!(clock::text_of(NOON + 60_000)),
            "another raising of an ask from another machine says the time the one \
             before it reached here"
        );
    }

    /// An ask kept by a daemon from before it said such a time is said
    /// to have reached here as it was raised, as the bell weighed it
    /// then: stamped as it was next heard, it rang once more at the
    /// update that brought this.
    #[test]
    fn an_ask_kept_from_before_reached_here_as_it_was_raised() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[afar(AT, "aa")], Heard::Without, NOON + 7_000);
        for one in &mut kept.asks {
            let _ = one
                .record
                .as_object_mut()
                .and_then(|said| said.remove(REACHED));
        }
        let now = served(&mut kept, &[afar(AT, "aa")], Heard::Without, NOON + 90_000);
        assert_eq!(
            reached(&now),
            json!(AT),
            "an ask kept before a daemon said when it reached here is stamped as it is heard"
        );
    }

    /// The time is kept with the ask through a start of the daemon, so
    /// the daemon that starts says the time the one before it did, its
    /// session heard or not: the shell rings nothing again for an ask
    /// that reached here before it began.
    #[test]
    fn a_daemon_that_starts_again_says_the_time_the_one_before_it_did() {
        let folder = std::env::temp_dir().join(format!("agents-reached-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the file");
        let path = folder.join("wants.json");
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[afar(AT, "aa")], Heard::Without, NOON + 7_000);
        kept.write(&path).expect("the asks kept are written");
        let (mut started, _) = Kept::read(&path);
        let unheard = served(&mut started, &[], Heard::Unheard, NOON + 1_800_000);
        let heard = served(
            &mut started,
            &[afar(AT, "aa")],
            Heard::Without,
            NOON + 3_600_000,
        );
        let _ = std::fs::remove_dir_all(&folder);
        assert_eq!(
            (reached(&unheard), reached(&heard)),
            (
                json!(clock::text_of(NOON + 7_000)),
                json!(clock::text_of(NOON + 7_000))
            ),
            "a daemon that started again says another time an ask from another machine \
             reached here, before its session is heard or once it is"
        );
    }
}
