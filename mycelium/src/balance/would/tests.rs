//! What a watch would do by the verdict it holds, in cases: when it
//! says a stop, an emptying or a start, what begins its count again,
//! how a line says it, and how a kept line reads it back.

use super::*;
use crate::balance::{Emptiest, MEASURES, Reading, Verdict, VerdictHeld, Watch};

mod abreast;
mod changed_list;
mod in_hand;
mod passed_over;

/// A pack whose watch holds `verdict` of `machine`, which it says
/// holds `sessions` and has no run in hand.
fn pack(verdict: Option<Verdict>, machine: Option<&str>, sessions: usize) -> Pack {
    Pack {
        emptiest: machine.map(|machine| Emptiest {
            machine: machine.to_owned(),
            sessions,
            cores: 96,
            cores_taken: 0.0,
            in_hand: Some(0),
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
    (lines.iter().zip(0_i64..))
        .map(|(pack, minute)| unbroken.take(Some(pack), &at(minute)))
        .collect()
}

/// What a watch says after a line holding `pack` read at each of
/// `minutes` after noon, in their order.
fn said_at(pack: &Pack, minutes: impl IntoIterator<Item = i64>) -> Vec<Option<Would>> {
    let mut unbroken = Unbroken::default();
    (minutes.into_iter())
        .map(|minute| unbroken.take(Some(pack), &at(minute)))
        .collect()
}

/// `machine` holding no session, with `taken` of its cores in hand.
fn working(machine: &str, taken: f64) -> Pack {
    let mut pack = fewer(machine, 0);
    if let Some(emptiest) = pack.emptiest.as_mut() {
        emptiest.cores_taken = taken;
    }
    pack
}

fn fewer(machine: &str, sessions: usize) -> Pack {
    pack(Some(Verdict::OneFewer), Some(machine), sessions)
}

fn would(act: Act, machine: Option<&str>, since: i64) -> Would {
    Would {
        act,
        machine: machine.map(str::to_owned),
        since: at(since),
        abreast: Vec::new(),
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

// A machine that gains a session is no longer one to stop, and the
// minutes it held none say nothing of how long it has held one.
#[test]
fn a_machine_that_gains_a_session_begins_the_count_again() {
    let mut lines = vec![fewer("skiff", 0); 15];
    lines.extend(vec![fewer("skiff", 1); 21]);
    let said = said(&lines);
    assert!(
        said[..35].iter().all(Option::is_none),
        "a machine that gained a session inside the count is said on the minutes before it"
    );
    assert_eq!(
        said[35],
        Some(would(Act::Empty, Some("skiff"), 15)),
        "twenty minutes after it gained a session, it isn't said to be emptied from then"
    );
}

// A machine with no session may still be at work: a run lent to it
// takes its cores and is no session. One with a core or more in hand
// is not one to stop, and the count waits until its work is done.
#[test]
fn a_machine_with_no_session_and_work_in_hand_isnt_said_to_stop() {
    let at_work = vec![working("skiff", 32.0); 25];
    assert!(
        said(&at_work).iter().all(Option::is_none),
        "a machine with 32 cores in hand and no session is said to stop"
    );
    let idle = vec![working("skiff", 0.9); 21];
    assert_eq!(
        said(&idle)[20],
        Some(would(Act::Stop, Some("skiff"), 0)),
        "a machine with under a core taken, as one that only keeps itself, is read as \
         at work"
    );
    let mut lines = vec![fewer("skiff", 0); 10];
    lines.extend(vec![working("skiff", 1.0); 2]);
    lines.extend(vec![fewer("skiff", 0); 21]);
    let said = said(&lines);
    assert!(
        said[..32].iter().all(Option::is_none),
        "the count ran on through two minutes running the machine had a core in hand"
    );
    assert_eq!(
        said[32],
        Some(would(Act::Stop, Some("skiff"), 12)),
        "twenty minutes after its work was done, it isn't said to stop from then"
    );
}

// The count is of lines read, so minutes no line was read in are
// minutes nobody saw the machine: two and a half minutes without a
// line, more than one missed, begins it again.
#[test]
fn minutes_no_line_was_read_in_begin_the_count_again() {
    let skiff = fewer("skiff", 0);
    let missed_one = said_at(&skiff, (0..=10).chain(12..=20));
    assert_eq!(
        missed_one.last(),
        Some(&Some(would(Act::Stop, Some("skiff"), 0))),
        "one line missed of twenty began the count again"
    );
    let missed_two = said_at(&skiff, (0..=10).chain(13..=33));
    assert!(
        missed_two[..31].iter().all(Option::is_none),
        "the count ran on over three minutes no line was read in"
    );
    assert_eq!(
        missed_two[31],
        Some(would(Act::Stop, Some("skiff"), 13)),
        "twenty minutes after lines were read again, it isn't said from then"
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
    let mut take = |minute| unbroken.take(Some(&skiff), &at(minute));
    assert!(
        (1..=20).all(|minute| take(minute).is_none()),
        "the count ran on through a line read at no time"
    );
    assert_eq!(
        take(21),
        Some(would(Act::Stop, Some("skiff"), 1)),
        "twenty minutes after the line read at no time, it isn't said from there"
    );
    // Set back to after the count began and before the line it
    // follows: only the last line's time says it went back.
    assert_eq!(
        take(15),
        None,
        "a line read before the one it follows, as by a clock set back, is counted on"
    );
    assert!(
        (16..=34).all(|minute| take(minute).is_none()),
        "the count ran on from before the clock was set back"
    );
    assert_eq!(
        take(35),
        Some(would(Act::Stop, Some("skiff"), 15)),
        "twenty minutes after the clock was set back, it isn't said from there"
    );
}

#[test]
fn an_emptiest_that_isnt_the_machine_held_says_nothing_and_breaks_the_count() {
    let mut lines = vec![fewer("skiff", 0); 37];
    if let Some(emptiest) = lines[15].emptiest.as_mut() {
        emptiest.machine = "tern".to_owned();
    }
    let said = said(&lines);
    assert!(
        said[..36].iter().all(Option::is_none),
        "another machine's sessions were read as the held machine's, or the count ran on \
         through a line that said nothing of them"
    );
    assert_eq!(
        said[36],
        Some(would(Act::Stop, Some("skiff"), 16)),
        "twenty minutes after its sessions were said again, it isn't said from then"
    );
}

#[test]
fn a_line_says_what_it_would_do_and_that_nothing_is_done() {
    let named = |machine: &str| machine.to_uppercase();
    let said = |act, machine| would(act, machine, 5).said(named);
    assert_eq!(
        said(Act::Stop, Some("skiff")),
        "; by that it would stop SKIFF, which holds no session, as held unbroken since \
         15 Dec 12:05Z, and nothing is done by this",
        "a stop isn't said with the machine as a line draws it and the day and minute \
         it began"
    );
    assert_eq!(
        said(Act::Empty, Some("skiff")),
        "; by that it would empty SKIFF and then stop it, held unbroken since 15 Dec \
         12:05Z, and nothing is done by this",
        "an emptying isn't said as one"
    );
    assert_eq!(
        said(Act::Start, None),
        "; by that it would start one more, held unbroken since 15 Dec 12:05Z, and \
         nothing is done by this",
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
        abreast: Vec::new(),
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

/// What one watch writes into each of `lines`, a minute apart from
/// noon, as what it would do: a line is the pack a reading made, or
/// none where the reading had no pack.
fn written(lines: &[Option<Pack>]) -> Vec<Option<Would>> {
    let mut watch = Watch::default();
    (lines.iter().zip(0_i64..))
        .map(|(pack, minute)| {
            let mut line = reading(Pack::default(), minute);
            line.pack = pack.clone().map(Box::new);
            watch.hold(&mut line);
            line.pack.and_then(|pack| pack.would)
        })
        .collect()
}

/// The pack a reading makes of two machines whose work fits on one
/// fewer, `skiff` to go first and holding no session: nothing held
/// in it, as before a watch looks.
fn read_fewer() -> Pack {
    Pack {
        machines: 2,
        held: None,
        ..fewer("skiff", 0)
    }
}

// What a watch would do is judged beside what it holds, so the watch
// that holds a line writes both into the line's pack, where a
// follower keeps them: a verdict said in eight lines is held, and one
// more is said as soon as it is.
#[test]
fn a_watch_writes_what_it_would_do_into_the_line_it_holds() {
    let more = Pack {
        machines: 2,
        verdict: Some(Verdict::OneMore),
        ..Pack::default()
    };
    let written = written(&vec![Some(more); 8]);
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

// A stop goes the same road: the watch holds one fewer of a machine
// from its tenth line, since it names none on fewer of its own, and
// twenty minutes of lines on writes the stop, begun at that tenth.
#[test]
fn a_watch_that_holds_one_fewer_twenty_minutes_writes_the_stop() {
    let written = written(&vec![Some(read_fewer()); 31]);
    assert!(
        written[..29].iter().all(Option::is_none),
        "a stop is written before one fewer was held of the machine twenty minutes"
    );
    assert_eq!(
        written[29],
        Some(would(Act::Stop, Some("skiff"), 9)),
        "twenty minutes after the watch first held it, the stop isn't written"
    );
}

// A reading with no pack, as where no machine that costs money
// answered, holds nothing: the watch counts it as a line and begins
// again, though the verdict is held anew by the line after.
#[test]
fn a_line_with_no_pack_begins_the_count_again() {
    let mut lines = vec![Some(read_fewer()); 37];
    lines[15] = None;
    let written = written(&lines);
    assert!(
        written[..36].iter().all(Option::is_none),
        "the count ran on through a line that had no pack"
    );
    assert_eq!(
        written[36],
        Some(would(Act::Stop, Some("skiff"), 16)),
        "twenty minutes after the line that held it again, the stop isn't written"
    );
}

// The line a follower keeps is the dry run's whole product, so it is
// held to its words: the three keys, a start naming no machine, and
// read back as it was said. One whose `would` a later build wrote
// more into costs the pack only that, what is held beside it read.
#[test]
fn a_kept_line_says_it_and_one_it_cant_read_costs_the_pack_only_that() {
    let kept = Pack {
        would: Some(would(Act::Stop, Some("skiff"), 0)),
        ..fewer("skiff", 0)
    };
    let mut line = serde_json::to_value(&kept).unwrap_or_default();
    assert_eq!(
        line["would"],
        serde_json::json!({
            "act": "stop", "machine": "skiff", "since": "2026-12-15T12:00:00Z",
        }),
        "a stop isn't kept by its three keys"
    );
    assert_eq!(
        serde_json::to_value(would(Act::Start, None, 0)).ok(),
        Some(serde_json::json!({"act": "start", "since": "2026-12-15T12:00:00Z"})),
        "a start is kept naming a machine"
    );
    assert_eq!(
        serde_json::from_value::<Pack>(line.clone()).ok(),
        Some(kept.clone()),
        "a line this build kept isn't read back as it was said"
    );
    line["would"]["by"] = serde_json::json!("tern");
    assert_eq!(
        serde_json::from_value::<Pack>(line).ok(),
        Some(Pack {
            would: None,
            ..kept
        }),
        "a `would` a later build wrote more into is read, or cost the pack more than it"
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
            "; by that it would start one more, held unbroken since 15 Dec 12:05Z, and \
             nothing is done by this"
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
