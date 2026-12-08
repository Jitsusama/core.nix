//! Whether the hour's call may run: no call of Joel's on, as `a-call-is-on`
//! says, no meeting of his within ten minutes of it, as the google
//! daemon's calendar says, and Joel away from the keys but for every other
//! hour, so cadence still has an hour to read. The test call takes no
//! camera of his, but it loads the machine, and a meeting may start a
//! call any moment.

use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// How long before and after a meeting the call keeps clear.
const CLEAR_MS: u64 = 10 * 60 * 1000;
/// How old the calendar's last read may be before it's trusted no more.
pub const STALE_MS: u64 = 60 * 60 * 1000;

/// What `a-call-is-on` said.
#[derive(Debug, PartialEq, Eq)]
pub enum Call {
    On,
    Off,
    /// It couldn't tell, or couldn't be run; taken as a call.
    Unknown(String),
}

/// How long `a-call-is-on` is given to answer: asked about this machine
/// alone it reads only PipeWire, at most about 2 s plus a pw-dump, and one
/// that hangs would leave the call running blind.
pub const ASKING: Duration = Duration::from_secs(5);

/// Asks `a-call-is-on` about this machine alone, since the test call loads
/// this machine and never the line, so a call on another of Joel's
/// machines isn't one it could spoil, and asking the peers waits up to 5 s
/// on a node slowed by a build.
pub fn a_call() -> Call {
    asking("a-call-is-on", &["--here"], ASKING)
}

/// Runs `program` with `args`, which exits 0 for a call, 1 for none and 69
/// when it can't tell; one that doesn't answer within `deadline` can't
/// tell either.
fn asking(program: &str, args: &[&str], deadline: Duration) -> Call {
    let mut child = match Command::new(program)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(error) => return Call::Unknown(format!("a-call-is-on couldn't run: {error}")),
    };
    let until = Instant::now() + deadline;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return match status.code() {
                    Some(0) => Call::On,
                    Some(1) => Call::Off,
                    code => Call::Unknown(format!("a-call-is-on exited {code:?}")),
                };
            }
            Ok(None) if Instant::now() < until => {
                // A child's exit can't be waited on with a deadline in std.
                thread::sleep(Duration::from_millis(20));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Call::Unknown(format!(
                    "a-call-is-on didn't answer in {} ms",
                    deadline.as_millis()
                ));
            }
            Err(error) => return Call::Unknown(format!("a-call-is-on: {error}")),
        }
    }
}

/// Whether a title's character may be printed: no control character, nor
/// one that reorders or hides the text around it.
fn printable(c: char) -> bool {
    !c.is_control()
        && !matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// One meeting from the calendar, its times in ms since 1970.
#[derive(Debug, PartialEq)]
pub struct Meeting {
    pub title: String,
    pub start: u64,
    pub end: u64,
}

/// The calendar as the daemon last read it.
#[derive(Debug, PartialEq)]
pub struct Calendar {
    pub read: u64,
    pub meetings: Vec<Meeting>,
}

/// The calendar from the google daemon's answer to a list of meetings.
/// A meeting Joel declined is left out, and so is a day-long one, which
/// holds a day rather than a call; one that has ended ends then.
pub fn calendar(answer: &Value) -> Result<Calendar, String> {
    if let Some(error) = answer.get("error") {
        return Err(format!("the google daemon refused: {error}"));
    }
    let read = answer["read"]
        .as_u64()
        .ok_or("the google daemon's answer has no read time")?;
    let records = answer["records"]
        .as_array()
        .ok_or("the google daemon's answer has no records")?;
    let meetings = records
        .iter()
        .map(|record| &record["meeting"])
        .filter(|meeting| meeting["allDay"] != true && meeting["answer"] != "no")
        .filter_map(|meeting| {
            let start = meeting["start"].as_u64()?;
            let end = meeting["end"].as_u64()?;
            let done = meeting["done"]["at"].as_u64().unwrap_or(end);
            Some(Meeting {
                // A title is anyone's text, and it's printed to a terminal
                // and the journal.
                title: meeting["title"]
                    .as_str()
                    .unwrap_or("a meeting")
                    .chars()
                    .filter(|c| printable(*c))
                    .collect(),
                start,
                end: end.min(done),
            })
        })
        .collect();
    Ok(Calendar { read, meetings })
}

/// Why a call that starts at `now` and lasts `run` ms may not run, if it
/// may not: a calendar read too long ago, or a meeting within ten minutes.
pub fn kept_clear(calendar: &Calendar, now: u64, run: u64) -> Option<String> {
    let age = now.saturating_sub(calendar.read);
    if age > STALE_MS {
        return Some(format!(
            "the calendar was last read {} min ago",
            age / 60_000
        ));
    }
    meeting_near(calendar, now, run)
}

/// The meeting within ten minutes of a call that starts at `now` and lasts
/// `run` ms, if there is one, however long ago the calendar was read.
fn meeting_near(calendar: &Calendar, now: u64, run: u64) -> Option<String> {
    calendar
        .meetings
        .iter()
        .find(|m| m.start < now + run + CLEAR_MS && m.end + CLEAR_MS > now)
        .map(|m| format!("{} is within 10 minutes", m.title))
}

/// How lately a key or a touch keeps Joel at the keys. The call's two
/// Chromiums take about 1.4 cores in his apps' own slice for two and a
/// half minutes, which took his apps' CPU wait from under 2 to 5.2% of a
/// minute at 10:35 EST on 7 December, so it keeps off while he works and
/// a pause to read or think, a quarter hour at most, doesn't end that.
pub const AT_THE_KEYS: u64 = 15 * 60;

/// How far apart the timer's ticks are, in seconds.
pub const HOUR: u64 = 60 * 60;

/// How far past its minute the timer's tick may be stamped and still be
/// the hour's own, in seconds: the timer's unit holds it a minute
/// accurate, and a wake-up under the heaviest load comes seconds late.
const ON_ITS_MINUTE: u64 = 2 * 60;

/// Why a run its timer's tick started isn't the hour's, if it isn't. The
/// timer ticked `ticked` microseconds since 1970 and ticks at `minute` past
/// each hour, UTC. A tick stamped off that minute is one systemd made
/// at once as the timer started: it counts a started timer's next tick
/// from its last, and finds it already past when the timer was stopped
/// over its minute. A switch starts a timer it finds stopped, so on
/// 7 December two switches each began a whole test call in their own
/// minute, after the timer had been stopped by hand. A machine that
/// slept over the minute ticks as it wakes, off its minute too, and
/// that hour is skipped the same: its line names both.
pub fn off_its_minute(ticked: u64, minute: u64) -> Option<String> {
    let past_the_hour = (ticked / 1_000_000) % HOUR;
    let late = (past_the_hour + HOUR - (minute % 60) * 60) % HOUR;
    (late >= ON_ITS_MINUTE).then(|| {
        format!(
            "its timer ticked at :{:02}, not at :{:02}, as one does at once when it starts \
             after its minute passed, or when the machine slept over it",
            past_the_hour / 60,
            minute % 60
        )
    })
}

/// The timer whose tick starts the hour's run.
pub const TIMER: &str = "call-under-load.timer";

/// How long after a tick a run that starts is that tick's own, in
/// seconds: systemd starts it within the second, and two minutes is
/// room for a machine under its heaviest load.
pub const OWN_TICK: u64 = 2 * 60;

/// When the timer last ticked, in seconds since 1970, from what systemd
/// shows of its `LastTriggerUSec` asked with `--timestamp=unix`, as
/// `LastTriggerUSec=@1796762100`; nothing from a timer that never
/// ticked, or from a time said any other way.
pub fn ticked_last(shown: &str) -> Option<u64> {
    let said = shown.trim().rsplit('=').next()?;
    said.strip_prefix('@')?.parse().ok()
}

/// When systemd told a run its timer ticked, in seconds since 1970, from
/// the microseconds in its environment; nothing from words that are no
/// number.
pub fn told_tick(told: Option<&str>) -> Option<u64> {
    Some(told?.trim().parse::<u64>().ok()? / 1_000_000)
}

/// Why a run that starts at `now` isn't the hour's, if it isn't: its
/// timer last ticked at `last`, both in seconds since 1970, and ticks at
/// `minute`, the minute the unit names ([`off_its_minute`]). A run told
/// no tick or no minute is one started by hand, and runs; so does one
/// whose minute is no number, and one whose timer last ticked longer
/// ago than a tick's own run starts ([`OWN_TICK`]): a hand started it,
/// and that tick says nothing of it.
pub fn off_the_tick(last: Option<u64>, minute: Option<&str>, now: u64) -> Option<String> {
    let last = last?;
    if now.saturating_sub(last) >= OWN_TICK {
        return None;
    }
    off_its_minute(last * 1_000_000, minute?.trim().parse().ok()?)
}

/// How old the last hour measured may be while Joel is at the keys and
/// the call still keeps off. An hour is stamped after its tick, as its
/// call ends, so the tick after it finds it under an hour old and the
/// tick after that finds it older: the call keeps off one hour in two
/// while he works, at half the load, and cadence, which reads an hour for
/// two, still has one. A tick that fires later than the measured one did
/// by more than that call's length, about three minutes, finds it over an
/// hour old and runs where it was meant to skip. That costs one call and
/// is accepted, since a wider bar would let an hour run by hand just
/// before a tick keep off the two after it, leaving cadence none. What
/// keeping off costs: cadence judges his apps over the hour before each
/// call, so it judges every other hour of them while he works, though
/// lag-watch keeps every minute; and a call of his on the tick that runs
/// leaves cadence an hour with none.
pub const MEASURED_WITHIN: u64 = HOUR;

/// Why the call starting at `now`, in seconds, and lasting `run` ms keeps
/// off for Joel at the keys, if it does: as `keeps_off` says, unless a
/// meeting near the next tick keeps that one off too, which would leave
/// two ticks unmeasured and cadence an hour with none, so the call runs
/// now rather than at neither. The calendar's age is `kept_clear`'s to judge, for this tick.
pub fn kept_off(
    calendar: &Calendar,
    runtime: &Path,
    state: &Path,
    now: u64,
    run: u64,
) -> Option<String> {
    if meeting_near(calendar, (now + HOUR) * 1000, run).is_some() {
        return None;
    }
    keeps_off(runtime, state, now)
}

/// Why the call keeps off for Joel at the keys at `now`, in seconds, if it
/// does, from the watcher's mark in `runtime` and rhythm's minutes and the
/// last hour written in `state`, where their writers keep them.
pub fn keeps_off(runtime: &Path, state: &Path, now: u64) -> Option<String> {
    let marked = runtime.join("someone-at-the-machine").exists();
    // rhythm's minutes unread say nothing of him, so the mark alone tells.
    let seen = std::fs::read_to_string(state.join("rhythm/seen")).unwrap_or_default();
    // An hour unread is none measured, so the call runs for it.
    let hour = std::fs::read_to_string(state.join("apps-under-load/hour.json")).unwrap_or_default();
    at_the_keys(marked, &seen, &hour, now)
}

/// Why the call keeps off at `now`, in seconds, if it does. Joel's there
/// while the watcher's mark is, `marked`, which it keeps for two minutes
/// after a key or a touch, or when rhythm's minutes `seen`, a second since
/// 1970 on each line, last saw him within `AT_THE_KEYS`. Minutes unread or
/// ahead of the clock say nothing, so the mark alone tells then. While
/// he's there the call keeps off only when `hour`, the last hour written,
/// was measured within `MEASURED_WITHIN`; one unread is none.
fn at_the_keys(marked: bool, seen: &str, hour: &str, now: u64) -> Option<String> {
    let last_seen = seen
        .lines()
        .rev()
        .find_map(|line| line.trim().parse::<u64>().ok());
    let why = if marked {
        "someone is at the machine, as the watcher's mark says".to_owned()
    } else {
        let ago = last_seen
            .filter(|at| *at <= now)
            .map(|at| now - at)
            .filter(|ago| *ago < AT_THE_KEYS)?;
        format!("Joel was at the keys {} min ago", ago / 60)
    };
    let measured = serde_json::from_str::<Value>(hour)
        .ok()
        .and_then(|hour| hour["at"].as_u64())
        .filter(|at| *at <= now && now - at < MEASURED_WITHIN)?;
    Some(format!(
        "{why}, and the last hour was measured {} min ago",
        (now - measured) / 60
    ))
}

/// Asks the google daemon at `socket` for Joel's meetings.
pub fn ask(socket: &Path) -> Result<Value, String> {
    let seen = |error: std::io::Error| format!("{}: {error}", socket.display());
    let mut stream = UnixStream::connect(socket).map_err(seen)?;
    let wait = Some(Duration::from_secs(10));
    stream.set_read_timeout(wait).map_err(seen)?;
    stream.set_write_timeout(wait).map_err(seen)?;
    stream
        .write_all(b"{\"id\":1,\"ask\":\"list\",\"kind\":\"meeting\"}\n")
        .map_err(seen)?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).map_err(seen)?;
    serde_json::from_str(&line).map_err(|error| format!("{}: {error}", socket.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const MIN: u64 = 60_000;

    #[test]
    fn the_ask_reads_each_exit_and_a_late_answer_as_can_t_tell() {
        // The exits get ten seconds, since these tests run in the package's
        // build, which can share a loaded builder; only the late one is short.
        let ask = |script: &str| asking("sh", &["-c", script], Duration::from_secs(10));
        assert_eq!(ask("exit 0"), Call::On);
        assert_eq!(ask("exit 1"), Call::Off);
        assert_eq!(
            ask("exit 69"),
            Call::Unknown("a-call-is-on exited Some(69)".into())
        );
        let started = Instant::now();
        assert_eq!(
            asking("sh", &["-c", "sleep 5"], Duration::from_millis(300)),
            Call::Unknown("a-call-is-on didn't answer in 300 ms".into())
        );
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "a late ask was waited on for {:?}",
            started.elapsed()
        );
    }

    // 17:00:00 UTC on 7 December 2026 is 1_796_662_800 s since 1970.
    #[test]
    fn a_tick_off_the_timer_s_minute_isn_t_the_hour_s() {
        let at = |minute: u64, second: u64| (1_796_662_800 + minute * 60 + second) * 1_000_000;
        assert_eq!(
            off_its_minute(at(35, 0), 35),
            None,
            "a tick on its minute was kept from its hour"
        );
        assert_eq!(
            off_its_minute(at(36, 59), 35),
            None,
            "a tick late by under two minutes was kept from its hour"
        );
        assert_eq!(
            off_its_minute(at(48, 18), 35).as_deref(),
            Some(
                "its timer ticked at :48, not at :35, as one does at once when it starts \
                 after its minute passed, or when the machine slept over it"
            ),
            "a tick thirteen minutes late was taken for the hour's"
        );
        assert!(
            off_its_minute(at(37, 0), 35).is_some(),
            "a tick two minutes late was taken for the hour's"
        );
        assert!(
            off_its_minute(at(34, 59), 35).is_some(),
            "a tick a second before its minute was taken for the hour's"
        );
        assert_eq!(
            off_its_minute(at(60, 30), 59),
            None,
            "a tick that ran into the next hour wasn't counted from its own minute"
        );
    }

    // 17:48:18 UTC on 7 December 2026, a tick thirteen minutes off :35.
    const LATE: u64 = 1_796_665_698;

    #[test]
    fn a_run_told_no_tick_or_no_minute_runs_and_one_told_both_is_judged() {
        assert!(
            off_the_tick(Some(LATE), Some("35"), LATE + 1).is_some(),
            "a run whose tick was thirteen minutes off its minute ran"
        );
        assert_eq!(
            off_the_tick(Some(LATE), Some(" 48\n"), LATE + 1),
            None,
            "a run whose tick was on its minute, said with space about it, was skipped"
        );
        for (ticked, minute) in [
            (None, Some("35")),
            (Some(LATE), None),
            (None, None),
            (Some(LATE), Some("")),
            (Some(LATE), Some("soon")),
        ] {
            assert_eq!(
                off_the_tick(ticked, minute, LATE + 1),
                None,
                "a run told {ticked:?} and {minute:?}, as one started by hand is, was skipped"
            );
        }
    }

    // On 8 December a timer started at 17:44:24 UTC ticked at once, off
    // its minute, and the run the 18:35:00 tick started was told that
    // tick again, since systemd tells a unit the first tick that started
    // it until its manager reads its units anew; it was skipped for it.
    #[test]
    fn a_tick_from_before_this_start_says_nothing_of_it() {
        let off = 1_796_751_864;
        let on = 1_796_754_900;
        assert_eq!(
            off_the_tick(Some(off), Some("35"), on),
            None,
            "a run was skipped for a tick fifty minutes before it started"
        );
        assert_eq!(
            off_the_tick(Some(off), Some("35"), off + OWN_TICK),
            None,
            "a run started as long after a tick as no tick's own is was judged by it"
        );
        assert!(
            off_the_tick(Some(off), Some("35"), off + OWN_TICK - 1).is_some(),
            "a run its timer started off its minute, begun late under load, ran"
        );
        assert!(
            off_the_tick(Some(off + 1), Some("35"), off).is_some(),
            "a tick stamped a second after the run read its clock wasn't taken as its own"
        );
    }

    #[test]
    fn the_timer_s_last_tick_is_read_as_systemd_shows_it() {
        for (shown, ticked) in [
            ("LastTriggerUSec=@1796762100", Some(1_796_762_100)),
            ("LastTriggerUSec=@1796762100\n", Some(1_796_762_100)),
            ("@1796762100", Some(1_796_762_100)),
            ("LastTriggerUSec=", None),
            ("LastTriggerUSec=n/a", None),
            ("LastTriggerUSec=Tue 2026-12-08 15:35:00 EST", None),
            ("LastTriggerUSec=@soon", None),
            ("", None),
        ] {
            assert_eq!(ticked_last(shown), ticked, "from {shown:?}");
        }
    }

    #[test]
    fn the_tick_systemd_told_a_run_is_read_in_seconds() {
        for (told, ticked) in [
            (Some(" 1796665698000000\n"), Some(LATE)),
            (Some("soon"), None),
            (Some("-1"), None),
            (Some(""), None),
            (None, None),
        ] {
            assert_eq!(told_tick(told), ticked, "from {told:?}");
        }
    }

    fn meeting(title: &str, start: u64, end: u64) -> Value {
        json!({"key": "meeting:1", "kind": "meeting",
               "meeting": {"title": title, "start": start, "end": end, "allDay": false,
                           "answer": "yes"}})
    }

    fn at(now: u64, records: Vec<Value>) -> Calendar {
        calendar(&json!({"read": now - MIN, "records": Value::Array(records)})).unwrap()
    }

    /// An hour as the call stamps it, a run's length after a tick `ticks`
    /// hours before `tick`.
    fn stamped(tick: u64, ticks: u64) -> String {
        format!("{{\"at\": {}}}", tick - ticks * 3600 + 200)
    }

    #[test]
    fn joel_at_the_keys_keeps_the_call_off_the_hour_after_one_measured() {
        let tick = 1_000_000;
        let last = stamped(tick, 1);
        assert_eq!(
            at_the_keys(true, "", &last, tick).as_deref(),
            Some(
                "someone is at the machine, as the watcher's mark says, \
                 and the last hour was measured 56 min ago"
            )
        );
        let seen = format!("{}\n{}\n", tick - 3600, tick - 14 * 60);
        assert_eq!(
            at_the_keys(false, &seen, &last, tick).as_deref(),
            Some("Joel was at the keys 14 min ago, and the last hour was measured 56 min ago"),
            "a pause shorter than a quarter hour ended his time at the keys"
        );
    }

    #[test]
    fn the_call_runs_with_joel_away_or_an_hour_gone_unmeasured() {
        let tick = 1_000_000;
        let by_hand = format!("{{\"at\": {}}}", tick - 29 * 60);
        assert!(
            at_the_keys(true, "", &by_hand, tick).is_some(),
            "an hour run by hand 29 min before a tick didn't keep that tick off"
        );
        assert_eq!(
            at_the_keys(true, "", &by_hand, tick + 3600),
            None,
            "an hour run by hand kept off the two ticks after it, leaving cadence none"
        );
        let last = stamped(tick, 1);
        let gone = format!("{}\n{}\n", tick - 14 * 60, tick - 15 * 60);
        assert_eq!(
            at_the_keys(false, &gone, &last, tick),
            None,
            "Joel gone a quarter hour kept the call off, or an earlier line was read as his last"
        );
        for seen in ["unreadable\n".to_owned(), format!("{}\n", tick + 60)] {
            assert_eq!(
                at_the_keys(false, &seen, &last, tick),
                None,
                "minutes of {seen:?} kept the call off though they say nothing"
            );
        }
        let just_before = format!("{{\"at\": {}}}", tick - 2 * 60);
        assert_eq!(
            at_the_keys(true, "", &just_before, tick + 3600),
            None,
            "an hour run by hand just before a tick kept off the two after it"
        );
        let skipped = stamped(tick, 2);
        let ahead = format!("{{\"at\": {}}}", tick + 60);
        for hour in [skipped.as_str(), ahead.as_str(), "", "{\"at\": \"soon\"}"] {
            assert_eq!(
                at_the_keys(true, "", hour, tick),
                None,
                "an hour of {hour:?} kept the call off though the one before was skipped"
            );
        }
    }

    #[test]
    fn the_call_keeps_off_at_the_keys_unless_a_meeting_takes_the_next_tick() {
        let root = std::env::temp_dir().join(format!("cul-tick-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (runtime, state) = (root.join("runtime"), root.join("state"));
        std::fs::create_dir_all(&runtime).expect("a runtime folder");
        std::fs::write(runtime.join("someone-at-the-machine"), "").expect("the mark");
        let tick = 1_000_000;
        crate::hour::write(
            &state.join("apps-under-load"),
            tick - 3600 + 200,
            &[],
            &json!({}),
        )
        .expect("the hour is written");
        let run = 10 * MIN;
        let clear = Calendar {
            read: tick * 1000 - MIN,
            meetings: Vec::new(),
        };
        let kept = kept_off(&clear, &runtime, &state, tick, run);
        let busy = Calendar {
            read: tick * 1000 - MIN,
            meetings: vec![Meeting {
                title: "Standup".into(),
                start: (tick + 65 * 60) * 1000,
                end: (tick + 80 * 60) * 1000,
            }],
        };
        let next_taken = kept_off(&busy, &runtime, &state, tick, run);
        // One meeting between the ticks and one past the next tick's call:
        // neither is near the next tick, so this one still keeps off.
        let meeting = |title: &str, from: u64, to: u64| Meeting {
            title: title.into(),
            start: (tick + from * 60) * 1000,
            end: (tick + to * 60) * 1000,
        };
        let around = Calendar {
            read: tick * 1000 - MIN,
            meetings: vec![meeting("Review", 25, 45), meeting("Planning", 85, 110)],
        };
        let around_kept = kept_off(&around, &runtime, &state, tick, run);
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            kept.is_some(),
            "a calendar read a minute ago with nothing on it ran the call at the keys"
        );
        assert!(
            around_kept.is_some(),
            "meetings clear of the next tick's call ran this one at the keys"
        );
        assert_eq!(
            next_taken, None,
            "a meeting taking the next tick kept this one off too, leaving cadence none"
        );
    }

    #[test]
    fn the_call_reads_joel_and_its_hour_where_their_writers_keep_them() {
        let root = std::env::temp_dir().join(format!("cul-keys-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (runtime, state) = (root.join("runtime"), root.join("state"));
        std::fs::create_dir_all(&runtime).expect("a runtime folder");
        let tick = 1_000_000;
        crate::hour::write(
            &state.join("apps-under-load"),
            tick - 3600 + 200,
            &[],
            &json!({}),
        )
        .expect("the hour is written");
        assert_eq!(keeps_off(&runtime, &state, tick), None, "no one was there");
        std::fs::write(runtime.join("someone-at-the-machine"), "").expect("the mark");
        let marked = keeps_off(&runtime, &state, tick);
        std::fs::remove_file(runtime.join("someone-at-the-machine")).expect("the mark goes");
        std::fs::create_dir_all(state.join("rhythm")).expect("rhythm's folder");
        std::fs::write(state.join("rhythm/seen"), format!("{}\n", tick - 60)).expect("seen");
        let seen = keeps_off(&runtime, &state, tick);
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            marked.is_some(),
            "the watcher's mark wasn't found in the runtime folder"
        );
        assert!(
            seen.is_some(),
            "rhythm's minutes weren't found in the state folder"
        );
    }

    #[test]
    fn a_meeting_within_ten_minutes_of_the_call_keeps_it_clear() {
        let now = 1_000 * MIN;
        let soon = at(
            now,
            vec![meeting("Book club", now + 13 * MIN, now + 60 * MIN)],
        );
        let why = kept_clear(&soon, now, 4 * MIN).unwrap();
        assert_eq!(why, "Book club is within 10 minutes");
        let just_over = at(now, vec![meeting("1:1", now - 30 * MIN, now - 9 * MIN)]);
        assert!(
            kept_clear(&just_over, now, 4 * MIN).is_some(),
            "a meeting that ended 9 minutes ago left the hour clear"
        );
    }

    #[test]
    fn a_meeting_further_off_leaves_the_call_to_run() {
        let now = 1_000 * MIN;
        let later = at(
            now,
            vec![meeting("Book club", now + 15 * MIN, now + 60 * MIN)],
        );
        assert_eq!(kept_clear(&later, now, 4 * MIN), None);
        let over = at(now, vec![meeting("1:1", now - 40 * MIN, now - 11 * MIN)]);
        assert_eq!(kept_clear(&over, now, 4 * MIN), None);
    }

    #[test]
    fn a_declined_day_long_or_ended_meeting_holds_no_call() {
        let now = 1_000 * MIN;
        let mut declined = meeting("Town hall", now, now + 60 * MIN);
        declined["meeting"]["answer"] = json!("no");
        let mut day = meeting("Holiday", now - 600 * MIN, now + 600 * MIN);
        day["meeting"]["allDay"] = json!(true);
        let mut ended = meeting("Review", now - 50 * MIN, now + 30 * MIN);
        ended["meeting"]["done"] = json!({"at": now - 20 * MIN, "how": "ended"});
        let calendar = at(now, vec![declined, day, ended]);
        assert_eq!(calendar.meetings.len(), 1);
        assert_eq!(kept_clear(&calendar, now, 4 * MIN), None);
    }

    #[test]
    fn a_calendar_read_over_an_hour_ago_is_not_trusted() {
        let now = 1_000 * MIN;
        let stale = calendar(&json!({"read": now - 61 * MIN, "records": []})).unwrap();
        let why = kept_clear(&stale, now, 4 * MIN).unwrap();
        assert_eq!(why, "the calendar was last read 61 min ago");
    }

    #[test]
    fn a_title_keeps_its_words_and_loses_what_would_rewrite_a_terminal() {
        let answer = json!({"read": 0, "records": [
            meeting("Plan\u{1b}[2J\u{202e}ning\u{200b} sync", 0, MIN)
        ]});
        // Without its escape, what's left of a terminal's command is plain text.
        assert_eq!(
            calendar(&answer).unwrap().meetings[0].title,
            "Plan[2Jning sync"
        );
    }

    #[test]
    fn an_answer_without_its_read_time_or_with_an_error_is_refused() {
        assert!(
            calendar(&json!({"records": []})).is_err(),
            "an answer without its read time was taken"
        );
        assert!(
            calendar(&json!({"error": {"kind": "busy"}})).is_err(),
            "an error was taken for an answer"
        );
    }
}
