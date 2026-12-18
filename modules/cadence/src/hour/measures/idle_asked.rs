//! How the idle sessions cadence asked ended: how many were asked in the
//! last whole hour, how many took a step, how many parked, a row a
//! machine. Each machine's own tick asks its sessions now, and nothing
//! said whether an ask moved anyone: on 17 December, 33 idle sessions
//! on the workers had sat unasked a week and no line showed it. Shown
//! and never judged: it is what a machine is packed by, and what says
//! whether asking keeps work moving (Joel, 16 Dec 20:22: "work should be
//! constantly moving towards done. we need flow, not scheduling").
//!
//! It takes no road of its own. Every machine's asks reach this one's
//! messages folder, and each asked session's presence is mirrored here,
//! so the asks are read from the one and each end from the other.

use std::collections::BTreeMap;

use super::{Class, Measure, count};
use crate::hour::put;
use crate::idle::{ANSWER_FOR, asked};
use crate::mesh::{Mesh, Message, Presence, stamped_at};

/// The key the card shows the count under.
pub const KEY: &str = "idle-asked";

/// How long an hour is, in seconds.
const HOUR: i64 = 3600;

/// The start and end of the hour counted at `now`: the last whole hour
/// of the clock that ended an answer's time ago or longer. So every ask
/// counted has had `ANSWER_FOR` to be answered, each ask is counted in
/// one hour only however late an hour runs, and an ask of the last few
/// minutes is counted by the next hour, never read here as unanswered.
fn counted(now: i64) -> (i64, i64) {
    let end = (now - ANSWER_FOR).div_euclid(HOUR) * HOUR;
    (end - HOUR, end)
}

/// How an asked session ended, as its newest presence says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum End {
    /// At work now, or it worked on past an answer's time after its ask.
    Stepped,
    /// Parked by the harness.
    Parked,
    /// It took a turn after its ask no longer than an answer, and sits.
    Sat,
    /// It has ended no turn since its ask.
    Unanswered,
    /// It has no presence, or its presence says it ended.
    Gone,
}

impl End {
    /// Read from `presence`, the newest of a session asked at `at`, in
    /// seconds, which `parked` says the harness's marker of.
    fn of(presence: Option<&Presence>, parked: bool, at: i64) -> Self {
        let Some(p) = presence.filter(|p| p.state != "ended") else {
            return Self::Gone;
        };
        if parked || p.state == "parked" {
            return Self::Parked;
        }
        if p.state == "busy" {
            return Self::Stepped;
        }
        match p.last_turn_ended().map(|ended| ended - at) {
            Some(after) if after >= ANSWER_FOR => Self::Stepped,
            Some(after) if after > 0 => Self::Sat,
            _ => Self::Unanswered,
        }
    }

    fn said(self) -> &'static str {
        match self {
            Self::Stepped => "took a step",
            Self::Parked => "parked",
            Self::Sat => "answered and sat",
            Self::Unanswered => "unanswered",
            Self::Gone => "gone",
        }
    }
}

/// What is said of `ends`, the ends of the sessions asked: how many were
/// asked, then how many took a step and how many parked, said even at
/// none, since those two are what the count is read for, then each
/// other end that some session came to.
fn tally(ends: &[End]) -> String {
    if ends.is_empty() {
        return "none".to_owned();
    }
    let of = |end: End| ends.iter().filter(|e| **e == end).count();
    let others = [End::Sat, End::Unanswered, End::Gone]
        .into_iter()
        .filter(|end| of(*end) > 0)
        .map(|end| format!(", {} {}", of(end), end.said()));
    let always = format!(
        "{}; {} {}, {} {}",
        ends.len(),
        of(End::Stepped),
        End::Stepped.said(),
        of(End::Parked),
        End::Parked.said()
    );
    std::iter::once(always).chain(others).collect()
}

/// What stands for the machine of a session with no presence to name
/// one.
const NOWHERE: &str = "on no machine read";

/// The measure of `asks`, each a session's address and the moment, in
/// seconds, of the last ask it was sent in the hour ending at `end`,
/// read against `presences` at `now` on the machine `here`, where
/// `parked` says the harness's marker of one of this machine's.
fn measured(
    asks: &BTreeMap<String, i64>,
    presences: &[Presence],
    parked: impl Fn(&Presence) -> bool,
    (end, now): (i64, i64),
    here: &str,
    owner: &str,
) -> Measure {
    let mut by_machine: BTreeMap<&str, Vec<End>> = BTreeMap::new();
    for (address, at) in asks {
        let presence = put::newest(presences, address, now);
        let machine = presence.map_or(NOWHERE, |p| {
            p.machine
                .as_deref()
                .filter(|m| !m.is_empty())
                .unwrap_or(here)
        });
        let parked = presence.is_some_and(|p| !put::mirrored(p, here) && parked(p));
        by_machine
            .entry(machine)
            .or_default()
            .push(End::of(presence, parked, *at));
    }
    let all: Vec<End> = by_machine.values().flatten().copied().collect();
    Measure {
        key: KEY.to_owned(),
        class: Class::Cells,
        says: format!(
            "idle sessions cadence asked in the hour to {}: {}",
            crate::clock(end),
            tally(&all)
        ),
        now: count(all.len()),
        target: None,
        owner: owner.to_owned(),
        behind: by_machine
            .iter()
            .map(|(machine, ends)| format!("{machine}: {}", tally(ends)))
            .collect(),
    }
}

/// The session `message` asks, where it is one of cadence's idle asks:
/// a question of cadence's own whose words open as a wake's do.
fn ask(message: &Message) -> Option<&str> {
    (message.from == crate::FROM && message.intent == "question")
        .then(|| asked(&message.text))
        .flatten()
}

/// The sessions cadence asked in the hour counted at `now`, from the
/// messages `mesh` holds, whichever machine's tick said them, and how
/// each ended by the presences it holds, for `owner`.
#[must_use]
pub fn read(mesh: &Mesh, now: i64, here: &str, owner: &str) -> Measure {
    let (start, end) = counted(now);
    let mut asks = BTreeMap::new();
    for message in mesh.sent_since_kept(start * 1000, |m| ask(m).is_some()) {
        let at = stamped_at(&message.id).map(|ms| ms / 1000);
        if let (Some(address), Some(at)) = (ask(&message), at.filter(|at| *at < end)) {
            let last = asks.entry(address.to_owned()).or_insert(at);
            *last = (*last).max(at);
        }
    }
    let listed = mesh.listed();
    let mut measure = measured(
        &asks,
        &listed.presences,
        |p| mesh.is_parked(&p.session),
        (end, now),
        here,
        owner,
    );
    if let Some(why) = listed.unlisted.filter(|_| !asks.is_empty()) {
        measure.says = format!(
            "{} (the presences couldn't be listed whole, so an end read as gone may be none: \
             {why})",
            measure.says
        );
    }
    measure
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// 17 December 2026 at 03:13:01 UTC, as the hour's timer starts it.
    const NOW: i64 = 1_797_477_181;
    /// 03:00 that day, the end of the hour counted then.
    const END: i64 = 1_797_476_400;

    /// A presence going by `address` in `state`, mirrored from `machine`
    /// where one is named, whose last turn ended at `turned`.
    fn presence(
        address: &str,
        state: &str,
        machine: Option<&str>,
        turned: Option<i64>,
    ) -> Presence {
        let turns = turned.map_or(json!({}), |at| {
            let began = jiff::Timestamp::from_second(at - 60).expect("a moment");
            json!({"last": {"at": began.to_string(), "duration_ms": 60_000}})
        });
        serde_json::from_value(json!({
            "session": format!("s-{address}"),
            "addresses": [address],
            "state": state,
            "at": "2026-12-17T03:09:00Z",
            "machine": machine,
            "usage": {"turns": turns},
        }))
        .expect("a presence")
    }

    fn asks(each: &[(&str, i64)]) -> BTreeMap<String, i64> {
        each.iter().map(|(a, at)| ((*a).to_owned(), *at)).collect()
    }

    fn unparked(_: &Presence) -> bool {
        false
    }

    #[test]
    fn the_hour_counted_is_the_last_whole_one_an_answers_time_gone() {
        assert_eq!(counted(NOW), (END - HOUR, END), "at thirteen past");
        assert_eq!(
            counted(END + ANSWER_FOR),
            (END - HOUR, END),
            "the moment the hour's last ask has had an answer's time"
        );
        assert_eq!(
            counted(END + ANSWER_FOR - 1),
            (END - 2 * HOUR, END - HOUR),
            "a second short of it, the hour before wasn't the one counted"
        );
        assert_eq!(
            counted(END + HOUR + ANSWER_FOR - 1),
            (END - HOUR, END),
            "an hour run fifty minutes late counted another hour's asks"
        );
    }

    #[test]
    fn each_asked_session_ends_as_its_newest_presence_says() {
        let at = END - 1800;
        let turned = |after: i64| Some(at + after);
        for (which, presence, parked, end) in [
            ("no presence", None, false, End::Gone),
            (
                "one that ended",
                Some(presence("A00001", "ended", None, turned(900))),
                false,
                End::Gone,
            ),
            (
                "one parked by its state",
                Some(presence("A00001", "parked", Some("w-1"), None)),
                false,
                End::Parked,
            ),
            (
                "one listening with the harness's marker",
                Some(presence("A00001", "listening", None, turned(30))),
                true,
                End::Parked,
            ),
            (
                "one in a turn",
                Some(presence("A00001", "busy", None, None)),
                false,
                End::Stepped,
            ),
            (
                "one that worked an answer's time past its ask",
                Some(presence("A00001", "listening", None, turned(ANSWER_FOR))),
                false,
                End::Stepped,
            ),
            (
                "one whose turn ended a second short of that",
                Some(presence(
                    "A00001",
                    "listening",
                    None,
                    turned(ANSWER_FOR - 1),
                )),
                false,
                End::Sat,
            ),
            (
                "one whose turn ended a second after its ask",
                Some(presence("A00001", "listening", None, turned(1))),
                false,
                End::Sat,
            ),
            (
                "one whose last turn ended as it was asked",
                Some(presence("A00001", "listening", None, turned(0))),
                false,
                End::Unanswered,
            ),
            (
                "one naming no turn",
                Some(presence("A00001", "listening", None, None)),
                false,
                End::Unanswered,
            ),
        ] {
            assert_eq!(End::of(presence.as_ref(), parked, at), end, "{which}");
        }
    }

    #[test]
    fn the_line_says_asked_stepped_and_parked_and_a_row_a_machine() {
        let at = END - 1800;
        let presences = [
            presence("A00001", "busy", Some("w-1"), None),
            presence("A00002", "parked", Some("w-1"), None),
            presence("A00003", "listening", Some("w-1"), Some(at - 5)),
            presence("A00004", "listening", Some("w-2"), Some(at + 30)),
            presence("A00005", "listening", None, Some(at + 2 * ANSWER_FOR)),
            presence("A00006", "listening", None, Some(at + 30)),
        ];
        let asked = asks(&[
            ("A00001", at),
            ("A00002", at),
            ("A00003", at),
            ("A00004", at),
            ("A00005", at),
            ("A00006", at),
            ("A00007", at),
        ]);
        let parked = |p: &Presence| p.session == "s-A00006";
        let m = measured(&asked, &presences, parked, (END, NOW), "laptop", "ORCH");
        let hour = crate::clock(END);
        assert_eq!(
            m.says,
            format!(
                "idle sessions cadence asked in the hour to {hour}: 7; 2 took a step, 2 parked, \
                 1 answered and sat, 1 unanswered, 1 gone"
            )
        );
        assert_eq!(
            m.behind,
            [
                "laptop: 2; 1 took a step, 1 parked",
                "on no machine read: 1; 0 took a step, 0 parked, 1 gone",
                "w-1: 3; 1 took a step, 1 parked, 1 unanswered",
                "w-2: 1; 0 took a step, 0 parked, 1 answered and sat",
            ],
            "a machine's row doesn't say its own asked, stepped and parked"
        );
        assert!(
            (m.now - 7.0).abs() < f64::EPSILON && m.target.is_none() && m.key == KEY,
            "the count isn't the sessions asked, or it is judged: {m:?}"
        );
        // This machine's marker says nothing of a session on another.
        let mirrored = |p: &Presence| p.session == "s-A00004";
        let m = measured(&asked, &presences, mirrored, (END, NOW), "laptop", "ORCH");
        assert!(
            m.behind
                .contains(&"w-2: 1; 0 took a step, 0 parked, 1 answered and sat".to_owned()),
            "a marker here parked a session mirrored from another machine: {:?}",
            m.behind
        );
        let none = measured(
            &asks(&[]),
            &presences,
            unparked,
            (END, NOW),
            "laptop",
            "ORCH",
        );
        assert_eq!(
            (none.says, none.behind),
            (
                format!("idle sessions cadence asked in the hour to {hour}: none"),
                Vec::new()
            ),
            "an hour with nobody asked"
        );
    }

    /// A message as the mesh holds it, stamped at `at`, in seconds.
    fn message(from: &str, intent: &str, at: i64, text: &str) -> Message {
        Message {
            v: 1,
            id: format!("{}-{from}-1-0000{:04x}", at * 1000 + 7, at % 65_536),
            at: String::new(),
            from: from.to_owned(),
            to: vec!["@A00001".to_owned()],
            intent: intent.to_owned(),
            text: text.to_owned(),
            pid: 1,
            re: None,
            supersedes: None,
            ends_hold: false,
        }
    }

    #[test]
    fn only_cadences_own_asks_of_the_hour_are_counted_each_session_once() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let mesh = Mesh {
            root: scratch.path().to_owned(),
        };
        let wake = |address: &str| {
            format!("{address}: this session has sat idle 0 h 20 min with a next step of its own")
        };
        let (first, last) = (END - HOUR, END - 1);
        std::fs::create_dir_all(scratch.path().join("mesh-workflow/messages")).expect("its folder");
        for sent in [
            message("CADENCE", "question", first, &wake("A00001")),
            // Asked twice in the hour, it is one session asked.
            message("CADENCE", "question", first + 600, &wake("A00002")),
            message("CADENCE", "question", last, &wake("A00002")),
            message("CADENCE", "question", first - 1, &wake("B00001")),
            message("CADENCE", "question", END, &wake("B00002")),
            message("CADENCE", "finding", first + 5, &wake("B00003")),
            message("ZE2DMZ", "question", first + 6, &wake("B00004")),
            message(
                "CADENCE",
                "question",
                first + 7,
                "cadence hour: B00005 on QEST-1 has sat idle 2 h 00 min",
            ),
            message(
                "CADENCE",
                "question",
                first + 8,
                &format!("As it was asked: {}", wake("B00006")),
            ),
        ] {
            mesh.send(&sent).expect("a message laid");
        }
        let m = read(&mesh, NOW, "laptop", "ORCH");
        assert!(
            m.says.contains(
                ": 2; 0 took a step, 0 parked, 2 gone (the presences couldn't be listed whole, so \
                 an end read as gone may be none: "
            ),
            "an ask outside the hour, a line that is no ask of cadence's, or a session asked \
             twice was counted, or a folder of presences unread wasn't said: {}",
            m.says
        );
        let presences = scratch.path().join("mesh-workflow/presence");
        std::fs::create_dir_all(&presences).expect("its presences");
        // Its last turn ended an answer's time past its first ask, and
        // before its last, which it has left unanswered.
        let turned = first + 600 + ANSWER_FOR;
        let on = presence("A00002", "listening", Some("w-1"), Some(turned));
        let kept = json!({
            "session": on.session, "addresses": on.addresses, "state": on.state,
            "at": on.at, "machine": on.machine, "usage": on.usage,
        });
        std::fs::write(presences.join("s-A00002.json"), kept.to_string()).expect("a presence kept");
        let m = read(&mesh, NOW, "laptop", "ORCH");
        assert_eq!(
            m.behind,
            [
                "on no machine read: 1; 0 took a step, 0 parked, 1 gone",
                "w-1: 1; 0 took a step, 0 parked, 1 unanswered",
            ],
            "a session asked twice wasn't read by its last ask: its turn ended an answer's time \
             past the first, and before the last"
        );
    }
}
