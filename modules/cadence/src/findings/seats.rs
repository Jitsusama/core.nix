//! This machine's sessions as the day reads them beside their logs:
//! which run through a pi host's resume, and how many say they ended a
//! turn in a stretch.

use super::gone::AHEAD_AT_MOST;
use crate::hour::put::mirrored;
use crate::mesh::{Presence, Rosters};

/// Whether `p` runs, as `running` says, or will again: while a pi host
/// on the machine `here` is `resuming`, each session of this machine's
/// not ended that its host resumes, as `rosters` says, since its pid is
/// dead until its presence is written again. No resume brings back a pi
/// of its own that went with the last boot, a conversation its host
/// dropped, or one whose host keeps no roster, so those are judged by
/// their pids as ever: the day runs once, and one read as running would
/// hide an idle seat until the next, where the hour, reading every
/// session not ended as reached, only asks its owner an hour longer.
/// What a session last worked on is in its log through a restart, so
/// the day judges it by that and needn't wait the resume out.
pub fn runs(
    p: &Presence,
    here: &str,
    resuming: bool,
    rosters: &Rosters,
    running: &impl Fn(&Presence) -> bool,
) -> bool {
    let ours = !mirrored(p, here);
    let kept = p
        .hosted
        .as_ref()
        .is_some_and(|h| rosters.resumes(&h.host, &p.session));
    (resuming && ours && p.state != "ended" && kept) || running(p)
}

/// How many sessions of the machine `here` say they ended a turn at
/// `since` or later, by `now`; one stamped more than `AHEAD_AT_MOST`
/// ahead isn't believed, nor is a seat mirrored from another machine
/// counted, as its log isn't here. The day holds the count against what
/// the logs here say of the same stretch.
pub fn turned(presences: &[Presence], here: &str, since: i64, now: i64) -> usize {
    presences
        .iter()
        .filter(|p| !mirrored(p, here))
        .filter_map(Presence::last_turn_ended)
        .filter(|at| *at >= since && *at - now <= AHEAD_AT_MOST)
        .count()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::DAY;
    use crate::mesh::Hosted;

    const NOW: i64 = 10 * DAY;

    fn stamp(at: i64) -> String {
        jiff::Timestamp::from_second(at)
            .expect("a time in range")
            .to_string()
    }

    /// A session's presence written at `NOW`, in a pi of its own, its
    /// last turn ended at `turn`, mirrored from the machine `on` if any.
    fn seat(state: &str, turn: Option<i64>, on: Option<&str>) -> Presence {
        let usage = turn.map_or(
            serde_json::Value::Null,
            |at| serde_json::json!({"turns": {"last": {"at": stamp(at), "duration_ms": 0}}}),
        );
        let mut made: Presence = serde_json::from_value(serde_json::json!({
            "session": "s-seat", "addresses": ["SEAT01"], "state": state,
            "at": stamp(NOW), "owner": {"pid": 1}, "usage": usage,
        }))
        .expect("a presence is read from its record");
        made.machine = on.map(str::to_owned);
        made
    }

    /// The same with no turn, as a conversation of the pi host
    /// `pi-host-a`.
    fn hosted(state: &str, on: Option<&str>) -> Presence {
        let mut made = seat(state, None, on);
        made.hosted = Some(Hosted {
            host: "pi-host-a".to_owned(),
            conversation: "s-seat".to_owned(),
        });
        made
    }

    /// The rosters with `pi-host-a`'s holding the sessions `held`.
    fn roster(held: &[&str]) -> Rosters {
        let held = held.iter().map(|&s| s.to_owned()).collect();
        Rosters(BTreeMap::from([("pi-host-a".to_owned(), Some(held))]))
    }

    /// While a pi host resumes, a session not ended that its roster
    /// holds runs, or one whose host's roster is torn, as one does
    /// whose pid says so: not one ended, one its host dropped, one whose
    /// host keeps no roster, a pi of its own, or another machine's, and
    /// none once no host resumes.
    #[test]
    fn a_resume_keeps_only_the_sessions_a_roster_holds_running() {
        let (dead, alive) = (|_: &Presence| false, |_: &Presence| true);
        let (holds, dropped) = (roster(&["s-seat"]), roster(&["s-other"]));
        let torn = Rosters(BTreeMap::from([("pi-host-a".to_owned(), None)]));
        let unkept = Rosters(BTreeMap::from([("pi-host-b".to_owned(), None)]));
        let (waiting, own) = (hosted("listening", None), seat("listening", None, None));
        let (over, far) = (hosted("ended", None), hosted("listening", Some("far")));
        assert_eq!(
            [
                runs(&waiting, "here", true, &holds, &dead),
                runs(&over, "here", true, &holds, &dead),
                runs(&waiting, "here", true, &dropped, &dead),
                runs(&waiting, "here", true, &torn, &dead),
                runs(&waiting, "here", true, &unkept, &dead),
                runs(&own, "here", true, &holds, &dead),
                runs(&far, "here", true, &holds, &dead),
                runs(&waiting, "here", false, &holds, &dead),
                runs(&own, "here", false, &holds, &alive),
            ],
            [true, false, false, true, false, false, false, false, true],
            "a resume didn't keep a session on its host's roster, or one torn, running, \
             kept one ended, dropped, with no roster kept, in a pi of its own or on \
             another machine, or outlasted itself"
        );
    }

    /// The turns this machine's sessions ended since a time are counted
    /// to the second, none stamped past five minutes ahead, none of
    /// another machine's.
    #[test]
    fn the_turns_ended_here_since_a_time_are_counted() {
        let since = NOW - 7200;
        let turns = [
            seat("listening", Some(NOW - 600), None),
            seat("parked", Some(since), None),
            seat("listening", Some(since - 1), None),
            seat("listening", Some(NOW + 300), None),
            seat("listening", Some(NOW + 301), None),
            seat("listening", None, None),
            seat("listening", Some(NOW - 600), Some("elsewhere")),
        ];
        assert_eq!(
            turned(&turns, "here", since, NOW),
            3,
            "a turn before the time, far ahead or another machine's was counted, or one \
             of this machine's since wasn't"
        );
    }
}
