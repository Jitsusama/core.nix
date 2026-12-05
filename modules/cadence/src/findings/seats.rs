//! This machine's sessions as the day reads them beside their logs:
//! which run through their pi host's resume, and how many say they ended
//! a turn in a stretch.

use std::collections::BTreeSet;

use crate::hour::measures;
use crate::hour::put::mirrored;
use crate::mesh::{Presence, Rosters};

/// The pi hosts of `started`, each by its name and when it last resumed
/// its conversations, that resume them at `now`, as the hour reads one.
pub fn resuming(started: &[(String, i64)], now: i64) -> BTreeSet<String> {
    started
        .iter()
        .filter(|(_, at)| measures::resuming(Some(&[*at]), now))
        .map(|(host, _)| host.clone())
        .collect()
}

/// Whether `p` runs, as `running` says, or will again: a session of the
/// machine `here`, not ended, whose own pi host is among those
/// `resuming` and resumes it, as `rosters` says, since its pid is dead
/// until its presence is written again. No resume brings back a pi of
/// its own that went with the last boot, a conversation its host
/// dropped, one whose host keeps no roster, or one whose host is down
/// while another starts, so those are judged by their pids as ever: the
/// day runs once, and one read as running would hide an idle seat until
/// the next, where the hour, reading every session not ended as
/// reached, only asks its owner an hour longer. What a session last
/// worked on is in its log through a restart, so the day judges it by
/// that and needn't wait the resume out.
pub fn runs(
    p: &Presence,
    here: &str,
    resuming: &BTreeSet<String>,
    rosters: &Rosters,
    running: &impl Fn(&Presence) -> bool,
) -> bool {
    let ours = !mirrored(p, here);
    let kept = p
        .hosted
        .as_ref()
        .is_some_and(|h| resuming.contains(&h.host) && rosters.resumes(&h.host, &p.session));
    (ours && p.state != "ended" && kept) || running(p)
}

/// How many sessions of the machine `here` say they ended a turn from
/// `since` to `until`, when the logs here were read: a turn ended after
/// that can't be in them, nor is a seat mirrored from another machine
/// counted, as its log isn't here. The day holds the count against what
/// the logs say of the same stretch.
pub fn turned(presences: &[Presence], here: &str, since: i64, until: i64) -> usize {
    presences
        .iter()
        .filter(|p| !mirrored(p, here))
        .filter_map(Presence::last_turn_ended)
        .filter(|at| (since..=until).contains(at))
        .count()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::DAY;
    use crate::mesh::Hosted;

    const NOW: i64 = 10 * DAY;

    /// A session's presence written at `NOW`, in a pi of its own, its
    /// last turn ended at `turn`, mirrored from the machine `on` if any.
    fn seat(state: &str, turn: Option<i64>, on: Option<&str>) -> Presence {
        let stamp = |at: i64| {
            let at = jiff::Timestamp::from_second(at).expect("a time in range");
            at.to_string()
        };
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
    /// `work-attended`.
    fn hosted(state: &str, on: Option<&str>) -> Presence {
        let mut made = seat(state, None, on);
        made.hosted = Some(Hosted {
            host: "work-attended".to_owned(),
            conversation: "s-seat".to_owned(),
        });
        made
    }

    /// The rosters with `work-attended`'s holding the sessions `held`.
    fn roster(held: &[&str]) -> Rosters {
        let held = held.iter().map(|&s| s.to_owned()).collect();
        Rosters(BTreeMap::from([("work-attended".to_owned(), Some(held))]))
    }

    /// A host resumes within a quarter hour of when it last did, either
    /// side, and not at the quarter hour.
    #[test]
    fn only_the_hosts_that_resumed_within_a_quarter_hour_resume() {
        let started = [
            ("work-attended", NOW - 60),
            ("work-background", NOW - 3600),
            ("home-attended", NOW + 899),
            ("home-background", NOW - 900),
        ]
        .map(|(host, at)| (host.to_owned(), at));
        assert_eq!(
            resuming(&started, NOW).into_iter().collect::<Vec<_>>(),
            ["home-attended", "work-attended"],
            "a host that resumed long since or at the quarter hour resumes, or one \
             that just did or is about to doesn't"
        );
    }

    /// While its own pi host resumes, a session not ended that the
    /// host's roster holds runs, or one whose host's roster is torn, as
    /// one does whose pid says so: not one ended, one its host dropped,
    /// one whose host keeps no roster, a pi of its own, or another
    /// machine's, and none while no host resumes or only another does.
    #[test]
    fn a_resume_keeps_only_the_sessions_a_roster_holds_running() {
        let (dead, alive) = (|_: &Presence| false, |_: &Presence| true);
        let (holds, dropped) = (roster(&["s-seat"]), roster(&["s-other"]));
        let torn = Rosters(BTreeMap::from([("work-attended".to_owned(), None)]));
        let unkept = Rosters(BTreeMap::from([("work-background".to_owned(), None)]));
        let (waiting, own) = (hosted("listening", None), seat("listening", None, None));
        let (over, far) = (hosted("ended", None), hosted("listening", Some("far")));
        let (none, its) = (
            BTreeSet::new(),
            BTreeSet::from(["work-attended".to_owned()]),
        );
        let another = BTreeSet::from(["work-background".to_owned()]);
        assert_eq!(
            [
                runs(&waiting, "here", &its, &holds, &dead),
                runs(&over, "here", &its, &holds, &dead),
                runs(&waiting, "here", &its, &dropped, &dead),
                runs(&waiting, "here", &its, &torn, &dead),
                runs(&waiting, "here", &its, &unkept, &dead),
                runs(&own, "here", &its, &holds, &dead),
                runs(&far, "here", &its, &holds, &dead),
                runs(&waiting, "here", &none, &holds, &dead),
                runs(&waiting, "here", &another, &holds, &dead),
                runs(&own, "here", &none, &holds, &alive),
            ],
            [
                true, false, false, true, false, false, false, false, false, true
            ],
            "its host's resume didn't keep a session on its roster, or one torn, running, \
             kept one ended, dropped, with no roster kept, in a pi of its own or on \
             another machine, or it ran with no host resuming or only another"
        );
    }

    /// The turns this machine's sessions ended in a stretch are counted
    /// to the second at both ends, none of another machine's.
    #[test]
    fn the_turns_ended_here_since_a_time_are_counted() {
        let since = NOW - 7200;
        let turns = [
            seat("listening", Some(NOW - 600), None),
            seat("parked", Some(since), None),
            seat("listening", Some(since - 1), None),
            seat("listening", Some(NOW), None),
            seat("listening", Some(NOW + 1), None),
            seat("listening", None, None),
            seat("listening", Some(NOW - 600), Some("elsewhere")),
        ];
        assert_eq!(
            turned(&turns, "here", since, NOW),
            3,
            "a turn before the stretch, after it or another machine's was counted, or \
             one of this machine's in it wasn't"
        );
    }
}
