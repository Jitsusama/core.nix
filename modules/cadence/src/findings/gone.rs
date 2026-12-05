//! Owners the flags name that no session answers as: which they are, how
//! their findings stay with the watcher meanwhile, and the line that tells
//! the orchestrator which flags to change.

use std::collections::{BTreeMap, BTreeSet};

use super::{Entry, update};
use crate::DAY;
use crate::day::Day;
use crate::judge::Finding;
use crate::mesh::Presence;

/// How long an owner's session may say nothing, parked or not running,
/// before its findings go to the watcher: half a day, so one a crash or a
/// reboot took down is first given back by its holder, and one the day's
/// run finds still reaches a session that can answer before it falls due.
pub const QUIET_AT_MOST: i64 = DAY / 2;

/// How far ahead of now a turn's end may read and still count: five
/// minutes of clock drift, so a time stamped ahead can't keep a seat at
/// work until it comes round.
const AHEAD_AT_MOST: i64 = 5 * 60;

/// The owners with no session to answer them, of those `owners` names and
/// those holding an open finding of the ledger's, found by a unit's name:
/// by each address's newest presence, none at all, or one quiet past
/// `QUIET_AT_MOST` that is parked or isn't `running`. A parked session is
/// told its findings as findings, which start no turn, so one parked all
/// day reads none of them: 7QEY1S's, parked from 00:31 on 18 November,
/// went late.
pub fn owners(
    owners: &BTreeMap<String, String>,
    ledger: &[Entry],
    presences: &[Presence],
    running: impl Fn(&Presence) -> bool,
    now: i64,
) -> BTreeSet<String> {
    let holding = ledger
        .iter()
        .filter(|e| e.open && e.kind.is_none())
        .filter_map(|e| e.owner.as_ref());
    owners
        .values()
        .chain(holding)
        .filter(|address| silent(address, presences, &running, now))
        .cloned()
        .collect()
}

/// Whether `address`'s session is at work on what it holds at `now`, so
/// the day can read whether its owner is on a finding: its newest
/// presence runs, or is parked for its holder to start again, and worked
/// within `QUIET_AT_MOST`: ended a turn, or, by `logged`, its log last
/// held a reply or tool result that recently, as `mesh::logs_worked`
/// reads it. The log stands in once midnight or a host's restart clears
/// a turn from the presence, and what it holds, not when it was written,
/// says when, since a host writes a log as it resumes it and rewrites a
/// presence with no turn taken. One that runs but has worked on nothing
/// for half a day reads nothing it's sent, so it isn't, nor is one stuck
/// in a turn that does nothing, nor one whose process has gone. A turn's
/// end or work more than `AHEAD_AT_MOST` ahead is passed over, not
/// believed. A presence mirrored from another machine has no log here,
/// so its own turn's end decides, and `running` says whether it runs
/// there, as [`seated`] reads it.
pub fn at_work(
    address: &str,
    presences: &[Presence],
    logged: &BTreeMap<String, i64>,
    running: &impl Fn(&Presence) -> bool,
    now: i64,
) -> bool {
    working(address, presences, logged, running, now).is_some()
}

/// Whether `address` takes work put to it from a hub at `now`: at work,
/// as [`at_work`] reads it, and not parked, since a parked session reads
/// no finding it's sent until it's started again.
pub fn takes(
    address: &str,
    presences: &[Presence],
    logged: &BTreeMap<String, i64>,
    running: &impl Fn(&Presence) -> bool,
    now: i64,
) -> bool {
    working(address, presences, logged, running, now).is_some_and(|p| p.state != "parked")
}

/// Whether any session is at work at `now`, which the day asks before
/// it reads who is on what: an address whose newest presence is at
/// work, as [`at_work`] reads it, on this machine or mirrored from
/// another. One a newer presence replaced says nothing, as it says
/// nothing of its address. A mirrored seat counts, since a machine whose
/// own sessions rest while the work goes on elsewhere would otherwise
/// never judge; one whose machine went quiet half a day ago isn't
/// there, as [`seated`] reads it. So a machine that slept past half a
/// day is judged once another is at work: its sessions have then been
/// off what they hold that long, whatever kept them.
pub fn anyone(
    presences: &[Presence],
    logged: &BTreeMap<String, i64>,
    running: &impl Fn(&Presence) -> bool,
    now: i64,
) -> bool {
    presences
        .iter()
        .flat_map(|p| &p.addresses)
        .any(|address| at_work(address, presences, logged, running, now))
}

/// Whether `p`, a session of this machine's, runs, as `running` says, or
/// will again: while a pi host here is `resuming`, each of its sessions
/// not ended, since their pids are dead until their presences are
/// written again, as the hour reads them. What a session last worked on
/// is in its log through a restart, so the day judges it by that and
/// needn't wait the resume out.
pub fn runs_here(p: &Presence, resuming: bool, running: &impl Fn(&Presence) -> bool) -> bool {
    (resuming && p.state != "ended") || running(p)
}

/// How many sessions of the machine `here` say they ended a turn at
/// `since` or later, by `now`; one stamped more than `AHEAD_AT_MOST`
/// ahead isn't believed, nor is a seat mirrored from another machine
/// counted, as its log isn't here. The day holds the count against what
/// the logs here say of the same stretch.
pub fn turned(presences: &[Presence], here: &str, since: i64, now: i64) -> usize {
    presences
        .iter()
        .filter(|p| !crate::hour::put::mirrored(p, here))
        .filter_map(Presence::last_turn_ended)
        .filter(|at| *at >= since && *at - now <= AHEAD_AT_MOST)
        .count()
}

/// Whether the session `p` is the presence of is at work at `now`, as
/// [`at_work`] reads a newest presence, for a presence already chosen.
/// One that says it ended isn't, whatever runs under its pid.
fn works(
    p: &Presence,
    logged: &BTreeMap<String, i64>,
    running: &impl Fn(&Presence) -> bool,
    now: i64,
) -> bool {
    let near = |at: &i64| *at - now <= AHEAD_AT_MOST;
    let worked = logged.get(&p.session).copied().filter(near);
    let turn = p.last_turn_ended().filter(near);
    (p.state == "parked" || (p.state != "ended" && running(p)))
        && worked.max(turn).is_some_and(|at| now - at <= QUIET_AT_MOST)
}

/// Whether `p` runs at `now`: one mirrored from a machine other than
/// `here` while it says it's there, written within `QUIET_AT_MOST`, since
/// its pid and boot are that machine's; one of this machine's as `running`
/// says.
pub fn seated(p: &Presence, here: &str, now: i64, running: &impl Fn(&Presence) -> bool) -> bool {
    if crate::hour::put::mirrored(p, here) {
        crate::hour::put::there(p, now)
    } else {
        running(p)
    }
}

/// `address`'s newest presence, should it be at work at `now`, as
/// [`at_work`] reads it.
fn working<'a>(
    address: &str,
    presences: &'a [Presence],
    logged: &BTreeMap<String, i64>,
    running: &impl Fn(&Presence) -> bool,
    now: i64,
) -> Option<&'a Presence> {
    newest(address, presences, now).filter(|p| works(p, logged, running, now))
}

/// When `p` was last written, in seconds, if it says.
fn said_at(p: &Presence) -> Option<i64> {
    p.at.as_str()
        .and_then(|t| t.parse::<jiff::Timestamp>().ok())
        .map(jiff::Timestamp::as_second)
}

/// The newest of `address`'s presences at `now`; one with no readable time
/// ranks below every dated one, and one stamped more than `AHEAD_AT_MOST`
/// ahead ranks nowhere, as the hour's does, since ranked it would hide the
/// session's real presence until the clock caught up.
pub fn newest<'a>(address: &str, presences: &'a [Presence], now: i64) -> Option<&'a Presence> {
    presences
        .iter()
        .filter(|p| p.addresses.iter().any(|a| a.eq_ignore_ascii_case(address)))
        .filter(|p| said_at(p).is_none_or(|at| at - now <= AHEAD_AT_MOST))
        .max_by_key(|p| said_at(p))
}

/// Whether `address` has no session to answer it at `now`, as [`owners`]
/// reads it: by its newest presence, none at all, or one quiet past
/// `QUIET_AT_MOST` that is parked or isn't `running`.
fn silent(
    address: &str,
    presences: &[Presence],
    running: &impl Fn(&Presence) -> bool,
    now: i64,
) -> bool {
    newest(address, presences, now).is_none_or(|p| {
        let quiet = said_at(p).is_none_or(|at| now - at > QUIET_AT_MOST);
        quiet && (p.state == "parked" || !running(p))
    })
}

/// Brings `ledger` up to `day` as `update` does, as though the owners in
/// `gone` weren't named: their open findings go back to nobody, keeping
/// their dates, so the watcher is told them once and one already late
/// isn't given a fresh day, and stay with it until a flag names a session
/// that answers. A must keeps the quest that filed it. One put to a hub
/// whose holder went goes back to its owner line first, the holders it
/// was put to kept, so the next time it's late it goes to one not yet
/// given it.
pub fn update_without(
    ledger: &mut Vec<Entry>,
    day: &Day,
    worse: &[Finding],
    owners: &BTreeMap<String, String>,
    known: &BTreeSet<String>,
    gone: &BTreeSet<String>,
) {
    let is_gone = |address: &str| gone.iter().any(|g| g.eq_ignore_ascii_case(address));
    let there: BTreeMap<String, String> = owners
        .iter()
        .filter(|(_, address)| !is_gone(address))
        .map(|(key, address)| (key.clone(), address.clone()))
        .collect();
    let known: BTreeSet<String> = known.iter().filter(|k| !is_gone(k)).cloned().collect();
    for entry in ledger.iter_mut().filter(|e| e.open && e.hub.is_some()) {
        if entry.owner.as_deref().is_some_and(is_gone) {
            entry.hub = None;
            entry.owner = None;
            entry.told = None;
        }
    }
    update(ledger, day, worse, &there, &known);
    for entry in ledger.iter_mut().filter(|e| e.open && e.kind.is_none()) {
        if entry.owner.as_deref().is_some_and(is_gone) {
            entry.owner = None;
            entry.told = None;
        }
    }
}

/// The owners in `gone` a flag names, or that hold an open finding by a
/// unit's name: a hub's holder that went holds none once `update_without`
/// gives its findings back, and no flag names it, so there's none to
/// change. Read from the ledger as it stood before.
#[must_use]
pub fn to_flag(
    owners: &BTreeMap<String, String>,
    ledger: &[Entry],
    gone: &BTreeSet<String>,
) -> BTreeSet<String> {
    gone.iter()
        .filter(|address| {
            owners.values().any(|a| a.eq_ignore_ascii_case(address))
                || ledger.iter().any(|e| {
                    e.open
                        && e.kind.is_none()
                        && e.hub.is_none()
                        && e.owner
                            .as_deref()
                            .is_some_and(|o| o.eq_ignore_ascii_case(address))
                })
        })
        .cloned()
        .collect()
}

/// What the orchestrator is told of the owners in `gone`, in one line
/// whatever their number: the flags that name each, so they can be
/// changed, and who has their findings meanwhile.
pub fn flags(
    owners: &BTreeMap<String, String>,
    gone: &BTreeSet<String>,
    watcher: Option<&str>,
) -> Option<String> {
    if gone.is_empty() {
        return None;
    }
    let each: Vec<String> = gone
        .iter()
        .map(|address| {
            let keys: Vec<&str> = owners
                .iter()
                .filter(|(_, a)| a.eq_ignore_ascii_case(address))
                .map(|(key, _)| key.as_str())
                .collect();
            if keys.is_empty() {
                format!("{address} (by a unit's name)")
            } else {
                format!("{address} ({})", keys.join(", "))
            }
        })
        .collect();
    let told = watcher.map_or_else(
        || "nobody is told their findings".to_owned(),
        |w| format!("{w} has their findings"),
    );
    Some(format!(
        "Owner flags name no live session for {}; {told} until the flags change",
        each.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::findings::tell;
    use crate::findings::tests::{day, found};
    use crate::holders;

    /// A session's presence as the mesh keeps it, last said at `at`.
    fn presence(address: &str, state: &str, at: i64, pid: u32) -> Presence {
        let at = jiff::Timestamp::from_second(at).expect("a time in range");
        serde_json::from_value(serde_json::json!({
            "addresses": [address],
            "state": state,
            "at": at.to_string(),
            "owner": {"pid": pid},
        }))
        .expect("a presence is read from its record")
    }

    fn named() -> BTreeMap<String, String> {
        [
            ("checks", "DEAD01"),
            ("code", "CRASHD"),
            ("crashes", "GONE01"),
            ("crashes:chrome", "LIVE01"),
            ("health", "RESTED"),
            ("switch", "PARKED"),
        ]
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .into()
    }

    #[test]
    fn an_owner_with_no_session_or_quiet_past_half_a_day_is_gone() {
        let now = 10 * DAY;
        let quiet = now - QUIET_AT_MOST - 1;
        let undated: Presence = serde_json::from_value(serde_json::json!({
            "addresses": ["LIVE01"],
            "state": "parked",
        }))
        .expect("a presence is read from its record");
        let presences = [
            // The newest of an address's presences counts, whatever the
            // order they're read in, and one with no time never does.
            presence("PARKED", "parked", quiet, 3),
            presence("PARKED", "busy", now - DAY, 1),
            undated,
            presence("LIVE01", "busy", now - DAY, 1),
            presence("DEAD01", "busy", quiet, 2),
            // Down an hour, as a crash or a reboot leaves it: its holder
            // gives it back first.
            presence("CRASHD", "busy", now - 3600, 2),
            presence("RESTED", "parked", now - QUIET_AT_MOST, 3),
        ];
        let running = |p: &Presence| p.owner.as_ref().and_then(|o| o.pid) == Some(1);
        let mut ledger = Vec::new();
        update(
            &mut ledger,
            &day("d1", DAY),
            &[found("failed:camera.service")],
            &named(),
            &holders::tests::known(),
        );
        ledger[0].owner = Some("UNIT01".to_owned());
        let gone = owners(&named(), &ledger, &presences, running, now);
        assert_eq!(
            gone.iter().map(String::as_str).collect::<Vec<_>>(),
            ["DEAD01", "GONE01", "PARKED", "UNIT01"],
            "an owner that can't answer was kept, or one that can was taken"
        );
    }

    /// An owner is on what it holds while its session works: one whose log
    /// holds work, or done with a turn within half a day, whichever is
    /// newer, parked since or not; never one that runs but has done none
    /// for longer, however fresh its presence, nor one stuck in a turn that
    /// does nothing, nor one whose process has gone.
    #[test]
    fn an_owner_is_at_work_while_its_session_takes_turns() {
        let now = 10 * DAY;
        let quiet = now - QUIET_AT_MOST - 1;
        let hour = now - 3600;
        // A session written at `now`, its pid, and its last turn's end; its
        // log goes by its session, never by its address.
        let seat = |address: &str, state: &str, pid: u32, turn: Option<i64>| -> Presence {
            let stamp = |at: i64| jiff::Timestamp::from_second(at).expect("a time in range");
            let usage = turn.map_or(serde_json::Value::Null, |turn| {
                serde_json::json!({"turns": {"last": {
                    "at": stamp(turn).to_string(), "duration_ms": 0}}})
            });
            serde_json::from_value(serde_json::json!({
                "session": format!("s-{address}"),
                "addresses": [address],
                "state": state,
                "at": stamp(now).to_string(),
                "owner": {"pid": pid},
                "usage": usage,
            }))
            .expect("a presence is read from its record")
        };
        let presences = [
            seat("INTURN", "busy", 1, Some(quiet)),
            seat("WEDGED", "busy", 1, None),
            seat("BUSYTN", "busy", 1, Some(hour)),
            seat("PARKED", "parked", 2, Some(hour)),
            seat("STALEP", "parked", 2, Some(quiet)),
            seat("IDLE01", "listening", 1, Some(quiet)),
            seat("FRESH1", "listening", 1, None),
            // Work its log holds since its presence's old turn counts.
            seat("TURNWN", "listening", 1, Some(quiet)),
            seat("TURNED", "listening", 1, Some(hour)),
            seat("LOGGED", "listening", 1, None),
            seat("CRASHD", "busy", 2, Some(hour)),
            seat("AHEAD1", "listening", 1, Some(now + DAY)),
            seat("AHEAD2", "busy", 1, Some(now + DAY)),
            seat("AHEAD3", "listening", 1, Some(now + DAY)),
            seat("NEAR01", "listening", 1, Some(now + 60)),
            // Five minutes ahead counts, as its bound's doc says, a second
            // more doesn't: written out, so the bound itself is held.
            seat("EDGE01", "listening", 1, Some(now + 5 * 60)),
            seat("EDGE02", "listening", 1, Some(now + 5 * 60 + 1)),
            seat("LOGAHD", "busy", 1, None),
            seat("LOGAH2", "listening", 1, None),
        ];
        let logged: BTreeMap<String, i64> = [
            ("INTURN", now - 60),
            ("WEDGED", quiet),
            ("FRESH1", quiet),
            ("TURNWN", now - 60),
            ("LOGGED", hour),
            ("CRASHD", now - 60),
            ("AHEAD2", now - 60),
            ("AHEAD3", now - 60),
            ("LOGAHD", now + DAY),
            ("LOGAH2", now + DAY),
        ]
        .into_iter()
        .map(|(address, at)| (format!("s-{address}"), at))
        .collect();
        let running = |p: &Presence| p.owner.as_ref().and_then(|o| o.pid) == Some(1);
        let working: Vec<&str> = [
            "AHEAD1", "AHEAD2", "AHEAD3", "BUSYTN", "CRASHD", "EDGE01", "EDGE02", "FRESH1",
            "IDLE01", "INTURN", "LOGAH2", "LOGAHD", "LOGGED", "NEAR01", "NOBODY", "PARKED",
            "STALEP", "TURNED", "TURNWN", "WEDGED",
        ]
        .into_iter()
        .filter(|a| at_work(a, &presences, &logged, &running, now))
        .collect();
        assert_eq!(
            working,
            [
                "AHEAD2", "AHEAD3", "BUSYTN", "EDGE01", "INTURN", "LOGGED", "NEAR01", "PARKED",
                "TURNED", "TURNWN",
            ],
            "a session not taking turns was read as on its findings, or one that is wasn't"
        );
    }

    /// A session's newest presence decides, one stamped far ahead deciding
    /// nothing, half a day to the second still counts, a turn outranks
    /// older work, a parked session takes no work from a hub, and one
    /// mirrored from another machine runs by its own word while it says
    /// it's there, and one of this machine's by its process, unless it
    /// says it ended.
    #[test]
    fn an_old_presence_and_another_machine_dont_mislead_at_work() {
        let now = 10 * DAY;
        let stamp = |at: i64| {
            jiff::Timestamp::from_second(at)
                .expect("a time in range")
                .to_string()
        };
        let seat = |address: &str, session: &str, state: &str, at: i64, turn: Option<i64>| {
            let usage = turn.map_or(serde_json::Value::Null, |turn| {
                serde_json::json!({"turns": {"last": {"at": stamp(turn), "duration_ms": 0}}})
            });
            serde_json::from_value::<Presence>(serde_json::json!({
                "session": session, "addresses": [address], "state": state,
                "at": stamp(at), "owner": {"pid": 1},
                "usage": usage,
            }))
            .expect("a presence is read from its record")
        };
        let mut remote = seat(
            "REMOTE",
            "s-remote",
            "listening",
            now - 60,
            Some(now - 3600),
        );
        remote.machine = Some("elsewhere".to_owned());
        remote.owner = None;
        // Mirrored and ended, or last written more than half a day ago.
        let mut ended = seat("ENDED1", "s-ended", "ended", now - 60, Some(now - 600));
        ended.machine = Some("elsewhere".to_owned());
        let mut stale = seat(
            "STALER",
            "s-stale",
            "listening",
            now - QUIET_AT_MOST - 3600,
            Some(now - QUIET_AT_MOST + 3600),
        );
        stale.machine = Some("elsewhere".to_owned());
        // This machine's, by name or none, its process gone.
        let mut gone = seat("GONE01", "s-gone", "busy", now, Some(now - 600));
        gone.owner = None;
        let mut named = seat("NAMED1", "s-named", "busy", now, Some(now - 600));
        named.machine = Some("here".to_owned());
        named.owner = None;
        let presences = [
            // Its log holding work half an hour ago.
            seat("WROTE1", "s-wrote1", "listening", now, None),
            // Moved to a new session that sits idle; the old one parked
            // with a turn an hour ago, written before it.
            seat("MOVED1", "s-old", "parked", now - 7200, Some(now - 3600)),
            seat("MOVED1", "s-new", "listening", now, None),
            // A working session, and a stale one stamped a day ahead.
            seat("SHADOW", "s-real", "listening", now, Some(now - 600)),
            seat("SHADOW", "s-fake", "ended", now + DAY, None),
            seat(
                "HALFDY",
                "s-half",
                "listening",
                now,
                Some(now - QUIET_AT_MOST),
            ),
            seat("PARKD2", "s-parkd2", "parked", now, Some(now - 600)),
            remote,
            ended,
            stale,
            gone,
            named,
            // This machine's, its process running, but ended.
            seat("ENDED2", "s-ended2", "ended", now, Some(now - 600)),
            // In a turn whose end is newer than its log's work, half a
            // day old.
            seat("BUSYMX", "s-busymx", "busy", now, Some(now - 600)),
        ];
        let logged: BTreeMap<String, i64> = [
            ("s-wrote1", now - 1800),
            ("s-busymx", now - QUIET_AT_MOST - 100),
        ]
        .into_iter()
        .map(|(session, at)| (session.to_owned(), at))
        .collect();
        let local = |p: &Presence| p.owner.as_ref().and_then(|o| o.pid) == Some(1);
        let running = |p: &Presence| seated(p, "here", now, &local);
        let all = [
            "BUSYMX", "ENDED1", "ENDED2", "GONE01", "HALFDY", "MOVED1", "NAMED1", "PARKD2",
            "REMOTE", "SHADOW", "STALER", "WROTE1",
        ];
        let working: Vec<&str> = all
            .into_iter()
            .filter(|a| at_work(a, &presences, &logged, &running, now))
            .collect();
        let taking: Vec<&str> = all
            .into_iter()
            .filter(|a| takes(a, &presences, &logged, &running, now))
            .collect();
        assert_eq!(
            (working, taking),
            (
                vec!["BUSYMX", "HALFDY", "PARKD2", "REMOTE", "SHADOW", "WROTE1"],
                vec!["BUSYMX", "HALFDY", "REMOTE", "SHADOW", "WROTE1"],
            ),
            "a turn or a log's work passed over, an older or far-ahead presence decided, \
             the half day's edge or a seat's machine was misread, or a parked one took \
             work"
        );
    }

    /// While a pi host resumes, each of its sessions not ended runs, as
    /// one does whose pid says so; and the turns this machine's sessions
    /// ended since a time are counted to the second, none stamped past
    /// five minutes ahead, none of another machine's.
    #[test]
    fn a_resume_keeps_sessions_running_and_the_turns_ended_here_are_counted() {
        let now = 10 * DAY;
        let since = now - 7200;
        let stamp = |at: i64| {
            jiff::Timestamp::from_second(at)
                .expect("a time in range")
                .to_string()
        };
        let seat = |state: &str, turn: Option<i64>, on: Option<&str>| {
            let usage = turn.map_or(
                serde_json::Value::Null,
                |at| serde_json::json!({"turns": {"last": {"at": stamp(at), "duration_ms": 0}}}),
            );
            let mut made: Presence = serde_json::from_value(serde_json::json!({
                "session": "s-seat", "addresses": ["SEAT01"], "state": state,
                "at": stamp(now), "owner": {"pid": 1}, "usage": usage,
            }))
            .expect("a presence is read from its record");
            made.machine = on.map(str::to_owned);
            made
        };
        let (dead, alive) = (|_: &Presence| false, |_: &Presence| true);
        let listening = seat("listening", None, None);
        let ended = seat("ended", None, None);
        assert_eq!(
            [
                runs_here(&listening, true, &dead),
                runs_here(&ended, true, &dead),
                runs_here(&listening, false, &dead),
                runs_here(&listening, false, &alive),
            ],
            [true, false, false, true],
            "a resume didn't keep a session running, kept an ended one, or outlasted itself"
        );
        let turns = [
            seat("listening", Some(now - 600), None),
            seat("parked", Some(since), None),
            seat("listening", Some(since - 1), None),
            seat("listening", Some(now + 300), None),
            seat("listening", Some(now + 301), None),
            listening,
            seat("listening", Some(now - 600), Some("elsewhere")),
        ];
        assert_eq!(
            turned(&turns, "here", since, now),
            3,
            "a turn before the time, far ahead or another machine's was counted, or one \
             of this machine's since wasn't"
        );
    }

    /// Someone is at work by the newest presence of an address, here or
    /// mirrored from another machine: not by one a newer session
    /// replaced, nor by a mirrored seat whose machine went quiet.
    #[test]
    fn someone_is_at_work_only_by_an_address_s_newest_presence() {
        let now = 10 * DAY;
        let stamp = |at: i64| {
            jiff::Timestamp::from_second(at)
                .expect("a time in range")
                .to_string()
        };
        // Parked or listening, written at `at`, with a turn ten minutes
        // ago unless `idle`; on the machine `on`, or this one by none.
        let seat = |address: &str, state: &str, at: i64, idle: bool, on: Option<&str>| {
            let usage = if idle {
                serde_json::Value::Null
            } else {
                serde_json::json!({"turns": {"last": {
                    "at": stamp(now - 600), "duration_ms": 0}}})
            };
            let mut made: Presence = serde_json::from_value(serde_json::json!({
                "session": format!("s-{address}-{at}"), "addresses": [address],
                "state": state, "at": stamp(at), "owner": {"pid": 1}, "usage": usage,
            }))
            .expect("a presence is read from its record");
            made.machine = on.map(str::to_owned);
            made
        };
        let replaced = [
            seat("MOVED1", "parked", now - 7200, false, None),
            seat("MOVED1", "listening", now, true, None),
        ];
        let elsewhere = |address: &str, at: i64, idle: bool| {
            seat(address, "listening", at, idle, Some("elsewhere"))
        };
        let moved_away = [
            seat("AWAY01", "parked", now - 7200, false, Some("here")),
            elsewhere("AWAY01", now - 60, true),
        ];
        let mirrored = [elsewhere("REMOTE", now - 60, false)];
        let gone_quiet = [elsewhere("REMOTE", now - DAY, false)];
        let mut own = replaced.to_vec();
        own.push(seat("WORKS1", "listening", now, false, None));
        let local = |p: &Presence| p.owner.as_ref().and_then(|o| o.pid) == Some(1);
        let running = |p: &Presence| seated(p, "here", now, &local);
        let logged = BTreeMap::new();
        let busy = |all: &[Presence]| anyone(all, &logged, &running, now);
        assert_eq!(
            [
                busy(&replaced[..]),
                busy(&moved_away[..]),
                busy(&mirrored[..]),
                busy(&gone_quiet[..]),
                busy(&own[..]),
                busy(&own[..0]),
            ],
            [false, false, true, false, true, false],
            "a replaced presence or a seat on a machine gone quiet read as someone at \
             work, or a newest working one, here or mirrored, didn't"
        );
    }

    #[test]
    fn a_gone_owners_findings_go_to_the_watcher_until_it_answers_again() {
        let mut ledger = Vec::new();
        let unit = "failed:garbage-bound-mon-2af2dh.service";
        let worse = [found("crashes:tec"), found("crashes:chrome"), found(unit)];
        let known = holders::tests::known();
        // An address found from a unit's name is matched whatever its case.
        let gone: BTreeSet<String> = ["GONE01".to_owned(), "2af2dh".to_owned()].into();
        let none = BTreeSet::new();
        let on = |ledger: &mut Vec<Entry>, date: &str, at: i64, gone: &BTreeSet<String>| {
            update_without(ledger, &day(date, at * DAY), &worse, &named(), &known, gone);
            let told = tell(ledger, date, Some("WATCH1"));
            told.into_iter().map(|(to, _)| to).collect::<Vec<String>>()
        };
        on(&mut ledger, "d1", 1, &none);
        ledger.push(Entry {
            key: "security:s2".to_owned(),
            kind: Some("hole".to_owned()),
            ..ledger[0].clone()
        });
        ledger[0].late = true;
        assert_eq!(
            on(&mut ledger, "d2", 2, &gone),
            ["WATCH1"],
            "the watcher wasn't told"
        );
        let owners: Vec<Option<&str>> = ledger.iter().map(|e| e.owner.as_deref()).collect();
        assert_eq!(
            (owners, ledger[0].due, ledger[0].late),
            (
                vec![None, Some("LIVE01"), None, Some("GONE01")],
                2 * DAY,
                true
            ),
            "a gone owner kept its finding, a late one got a fresh day, or a must moved"
        );
        assert!(
            on(&mut ledger, "d3", 3, &gone).is_empty(),
            "the watcher was told twice"
        );
        assert_eq!(
            on(&mut ledger, "d4", 4, &none),
            ["2AF2DH", "GONE01"],
            "an owner back on the mesh didn't take its findings again"
        );
    }

    #[test]
    fn the_orchestrator_is_told_in_a_line_which_flags_name_a_gone_owner() {
        let gone: BTreeSet<String> = [
            "GONE01".to_owned(),
            "PARKED".to_owned(),
            "UNIT01".to_owned(),
        ]
        .into();
        assert_eq!(
            [
                flags(&named(), &gone, Some("WATCH1")),
                flags(&named(), &["GONE01".to_owned()].into(), None),
                flags(&named(), &BTreeSet::new(), Some("WATCH1")),
            ],
            [
                Some(
                    "Owner flags name no live session for GONE01 (crashes), PARKED (switch), \
                     UNIT01 (by a unit's name); WATCH1 has their findings until the flags change"
                        .to_owned()
                ),
                Some(
                    "Owner flags name no live session for GONE01 (crashes); nobody is told \
                     their findings until the flags change"
                        .to_owned()
                ),
                None,
            ],
            "the orchestrator wasn't told which flags to change, or who has their findings"
        );
    }
}
