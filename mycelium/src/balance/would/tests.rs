//! What a watch would do by the verdict it holds, in cases: when it
//! says a stop, an emptying or a start, what begins its count again,
//! how a line says it, and how a kept line reads it back.

use super::*;
use crate::balance::{Emptiest, MEASURES, Reading, Verdict, VerdictHeld, Watch};

/// A pack whose watch holds `verdict` of `machine`, which it says
/// holds `sessions`.
fn pack(verdict: Option<Verdict>, machine: Option<&str>, sessions: usize) -> Pack {
    Pack {
        emptiest: machine.map(|machine| Emptiest {
            machine: machine.to_owned(),
            sessions,
            cores: 96,
            cores_taken: 0.0,
        }),
        verdict,
        held: Some(VerdictHeld {
            verdict,
            machine: machine.map(str::to_owned),
            readings: 10,
            taken: None,
        }),
        ..Pack::default()
    }
}

/// The time of the line read `minutes` after noon.
fn at(minutes: i64) -> String {
    format!(
        "2026-12-15T{:02}:{:02}:00Z",
        12 + minutes / 60,
        minutes % 60
    )
}

/// What a watch says after each of `lines`, a minute apart from
/// noon.
fn said(lines: &[Pack]) -> Vec<Option<Would>> {
    let mut unbroken = Unbroken::default();
    let minutes = 0..i64::try_from(lines.len()).unwrap_or(0);
    (lines.iter().zip(minutes))
        .map(|(pack, minute)| unbroken.take(Some(pack), &at(minute)))
        .collect()
}

fn fewer(machine: &str, sessions: usize) -> Pack {
    pack(Some(Verdict::OneFewer), Some(machine), sessions)
}

fn would(act: Act, machine: Option<&str>, since: i64) -> Would {
    Would {
        act,
        machine: machine.map(str::to_owned),
        since: at(since),
    }
}

#[test]
fn one_fewer_held_twenty_minutes_of_an_empty_machine_would_stop_it() {
    let lines = vec![fewer("skiff", 0); 22];
    let said = said(&lines);
    assert_eq!(
        said[19], None,
        "nineteen minutes after the first line that held it, it is said too soon"
    );
    assert_eq!(
        said[20],
        Some(would(Act::Stop, Some("skiff"), 0)),
        "twenty minutes on, the machine that holds no session isn't said to stop"
    );
    assert_eq!(
        said[21],
        Some(would(Act::Stop, Some("skiff"), 0)),
        "a line later it no longer says so, or its count began again"
    );
}

#[test]
fn a_machine_that_holds_sessions_would_be_emptied_first() {
    let lines = vec![fewer("skiff", 3); 21];
    assert_eq!(
        said(&lines)[20],
        Some(would(Act::Empty, Some("skiff"), 0)),
        "a machine holding three sessions is said to stop, or nothing is said of it"
    );
}

#[test]
fn a_machine_just_emptied_is_quiet_the_whole_count_before_it_would_stop() {
    let mut lines = vec![fewer("skiff", 2); 21];
    lines.extend(vec![fewer("skiff", 0); 21]);
    let said = said(&lines);
    assert_eq!(
        said[20],
        Some(would(Act::Empty, Some("skiff"), 0)),
        "a machine holding sessions for the whole count isn't said to be emptied"
    );
    assert_eq!(
        said[21], None,
        "the line after its sessions left, it is said to stop or still to empty"
    );
    assert_eq!(
        said[41],
        Some(would(Act::Stop, Some("skiff"), 21)),
        "twenty minutes after its sessions left, it isn't said to stop from then"
    );
}

#[test]
fn a_line_that_reads_sessions_wrongly_for_a_minute_stops_nothing() {
    let mut lines = vec![fewer("skiff", 2); 20];
    lines.push(fewer("skiff", 0));
    assert_eq!(
        said(&lines)[20],
        None,
        "one line saying no session, after twenty that said two, stops the machine"
    );
}

#[test]
fn one_more_held_would_start_one_at_once() {
    let lines = [pack(Some(Verdict::OneMore), None, 0)];
    assert_eq!(
        said(&lines)[0],
        Some(would(Act::Start, None, 0)),
        "one more, held, waits as one fewer does"
    );
}

#[test]
fn a_line_that_holds_nothing_begins_the_count_again() {
    let mut lines = vec![fewer("skiff", 0); 10];
    lines.push(pack(None, None, 0));
    lines.extend(vec![fewer("skiff", 0); 21]);
    let said = said(&lines);
    assert_eq!(
        said[20], None,
        "twenty minutes after the first line, with one between that held nothing, it is said"
    );
    assert_eq!(
        said[31],
        Some(would(Act::Stop, Some("skiff"), 11)),
        "twenty minutes after the line that held it again, it isn't said from that line"
    );
}

#[test]
fn another_machine_named_begins_the_count_again() {
    let mut lines = vec![fewer("skiff", 0); 15];
    lines.extend(vec![fewer("tern", 0); 21]);
    let said = said(&lines);
    assert_eq!(
        said[20], None,
        "a machine named five minutes ago is said on the minutes another was named"
    );
    assert_eq!(
        said[35],
        Some(would(Act::Stop, Some("tern"), 15)),
        "twenty minutes after it was first named, the second machine isn't said"
    );
}

#[test]
fn they_stay_as_they_are_says_nothing_and_breaks_the_count() {
    let mut lines = vec![fewer("skiff", 0); 19];
    lines.push(pack(Some(Verdict::AsIs), None, 0));
    lines.push(fewer("skiff", 0));
    let said = said(&lines);
    assert_eq!(said[19], None, "a line that holds they stay says an act");
    assert_eq!(
        said[20], None,
        "the count ran on through a line that held they stay as they are"
    );
}

#[test]
fn a_line_read_at_no_time_or_an_earlier_one_begins_the_count_again() {
    let mut unbroken = Unbroken::default();
    let skiff = fewer("skiff", 0);
    assert_eq!(
        unbroken.take(Some(&skiff), &at(0)),
        None,
        "the first line that holds it says an act"
    );
    assert_eq!(
        unbroken.take(Some(&skiff), "no time"),
        None,
        "a line read at no time it says is counted"
    );
    assert_eq!(
        unbroken.take(Some(&skiff), &at(30)),
        None,
        "the count ran on through a line read at no time"
    );
    assert_eq!(
        unbroken.take(Some(&skiff), &at(10)),
        None,
        "a line read before the one it follows, as by a clock set back, is counted on"
    );
    assert_eq!(
        unbroken.take(Some(&skiff), &at(30)),
        Some(would(Act::Stop, Some("skiff"), 10)),
        "twenty minutes after the clock was set back, it isn't said from there"
    );
}

#[test]
fn an_emptiest_that_isnt_the_machine_held_says_nothing() {
    let mut lines = vec![fewer("skiff", 0); 21];
    if let Some(emptiest) = lines[20].emptiest.as_mut() {
        emptiest.machine = "tern".to_owned();
    }
    assert_eq!(
        said(&lines)[20],
        None,
        "another machine's sessions were read as the held machine's"
    );
}

#[test]
fn a_line_says_what_it_would_do_and_that_nothing_is_done() {
    let named = |machine: &str| machine.to_uppercase();
    let said = |act, machine| would(act, machine, 5).said(named);
    assert_eq!(
        said(Act::Stop, Some("skiff")),
        "; by that it would stop SKIFF, which holds no session, held unbroken since \
         12:05Z, and nothing is done by this",
        "a stop isn't said with the machine as a line draws it and the minute it began"
    );
    assert_eq!(
        said(Act::Empty, Some("skiff")),
        "; by that it would empty SKIFF and then stop it, held unbroken since 12:05Z, \
         and nothing is done by this",
        "an emptying isn't said as one"
    );
    assert_eq!(
        said(Act::Start, None),
        "; by that it would start one more, held unbroken since 12:05Z, and nothing is \
         done by this",
        "a start isn't said as one"
    );
    assert_eq!(
        said(Act::Stop, None),
        "",
        "a stop of no machine named is said"
    );
    let odd = Would {
        act: Act::Start,
        machine: None,
        since: "then\n".to_owned(),
    };
    assert_eq!(
        odd.said(named),
        "; by that it would start one more, and nothing is done by this",
        "a since that is no time is printed"
    );
}

/// A reading whose pack is `pack`, read `minute` minutes after noon.
fn reading(pack: Pack, minute: i64) -> Reading {
    Reading {
        measures: MEASURES.to_owned(),
        at: at(minute),
        machines: Vec::new(),
        imbalance: None,
        paid: None,
        pack: Some(Box::new(pack)),
        flags: Vec::new(),
        held: None,
    }
}

// What a watch would do is judged beside what it holds, so the watch
// that holds a line writes both into the line's pack, where a
// follower keeps them: a verdict said in eight lines is held, and one
// more is said as soon as it is.
#[test]
fn a_watch_writes_what_it_would_do_into_the_line_it_holds() {
    let mut watch = Watch::default();
    let written: Vec<Option<Would>> = (0..8)
        .map(|minute| {
            let said = Pack {
                machines: 2,
                verdict: Some(Verdict::OneMore),
                ..Pack::default()
            };
            let mut line = reading(said, minute);
            watch.hold(&mut line);
            line.pack.and_then(|pack| pack.would)
        })
        .collect();
    assert_eq!(
        written.last(),
        Some(&Some(would(Act::Start, None, 7))),
        "one more, held by the eighth line, isn't written into it"
    );
    assert_eq!(
        written.get(6),
        Some(&None),
        "a start is written before the verdict is held"
    );
}

// The reading a person looks at says it too, after what the watch
// holds, so nobody reads a line of JSON to learn what would be done.
#[test]
fn the_reading_a_person_looks_at_says_what_would_be_done() {
    let said = Pack {
        machines: 2,
        would: Some(would(Act::Start, None, 5)),
        ..pack(Some(Verdict::OneMore), None, 0)
    };
    let shown = crate::balance::said(&reading(said, 6), "realm", 400, false);
    let shown = shown.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        shown.contains(
            "; by that it would start one more, held unbroken since 12:05Z, and nothing is \
             done by this"
        ),
        "what the watch would do isn't said under the table: {shown}"
    );
}

// A pack is read apart from its line, so one that can't be read at
// all, as with a number past any counted, costs the line only its
// pack, and with it what the watch would do.
#[test]
fn a_kept_line_whose_pack_cant_be_read_at_all_reads_with_no_pack() {
    let line = r#"{"measures":"m","at":"2026-12-15T12:00:00Z","machines":[],
        "flags":[],"pack":{"machines":1e999}}"#;
    let read = serde_json::from_str::<Reading>(line).ok();
    assert_eq!(
        read.map(|reading| reading.pack),
        Some(None),
        "a pack that can't be read cost its line, or was read"
    );
}

#[test]
fn what_a_later_build_says_more_of_reads_as_none_said() {
    let known = r#"{"act":"stop","machine":"skiff","since":"2026-12-15T12:00:00Z"}"#;
    assert_eq!(
        serde_json::from_str::<Would>(known).ok(),
        Some(would(Act::Stop, Some("skiff"), 0)),
        "a line this build wrote isn't read back as it was said"
    );
    let later = r#"{"act":"stop","machine":"skiff","since":"x","by":"tern"}"#;
    assert!(
        serde_json::from_str::<Would>(later).is_err(),
        "a part this build doesn't know was read past"
    );
}
