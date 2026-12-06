use std::fmt::Write as _;

use super::*;

/// The end of the hour judged, on a minute's start.
const NOW: i64 = 1_794_700_800;

/// A slice's stalls in a window: its group, and how much of the window
/// some of it waited for a CPU, on memory and on the disk, in percent;
/// all of it waited half that, so which a line reads is told apart.
type Stalled = (&'static str, f64, f64, f64);

/// What the drive said in a window: reads, milliseconds reading, the
/// share of it io.cost reckons used, and its rate.
#[derive(Clone, Copy)]
struct Room {
    reads: u64,
    read_ms: u64,
    used: f64,
    vrate: f64,
}

/// A drive at its usual 0.8 ms a read on 1,200 reads a window, a tenth
/// used, at full rate.
const ROOMY: Room = Room {
    reads: 1_200,
    read_ms: 960,
    used: 0.1,
    vrate: 100.0,
};

/// A ten-second window ending at `ended`, with `stalls`, and the drive as
/// `room` says where it says.
fn window(ended: i64, stalls: &[Stalled], room: Option<Room>) -> String {
    let stalls: serde_json::Map<String, Value> = stalls
        .iter()
        .map(|&(group, cpu, memory, io)| {
            let stall = serde_json::json!({
                "cpu_some": cpu, "cpu_full": cpu / 2.0, "memory_some": memory,
                "memory_full": memory / 2.0, "io_some": io, "io_full": io / 2.0
            });
            (group.to_owned(), stall)
        })
        .collect();
    let mut window = serde_json::json!({"ended": ended, "seconds": 10.0, "stalls": stalls});
    if let Some(room) = room {
        window["drive"] = serde_json::json!({
            "reads": room.reads, "read_ms": room.read_ms,
            "used": room.used, "vrate": room.vrate
        });
    }
    window.to_string()
}

/// Joel's slices quiet, and the agents' and the machine's loaded as the
/// old line judged them past: the agents waiting 30% for a CPU and 40% on
/// the disk, the machine 50%, 10% on memory and 20% on the disk.
const QUIET: [Stalled; 5] = [
    ("app", 0.5, 0.0, 0.0),
    ("session", 0.5, 0.0, 0.0),
    ("jobs-work", 0.0, 0.0, 0.0),
    ("agents", 30.0, 0.0, 40.0),
    ("machine", 50.0, 10.0, 20.0),
];

/// The hour's windows, six a minute for each of `minutes` minutes before
/// `NOW`, each given by `each` from its minute, counted from the hour's
/// first.
fn hour(minutes: i64, each: impl Fn(i64) -> (Vec<Stalled>, Option<Room>)) -> String {
    (0..minutes).fold(String::new(), |mut text, minute| {
        let (stalls, room) = each(minute);
        for tick in 1..=6 {
            let ended = NOW - 3600 + minute * 60 + tick * 10 - 1;
            writeln!(text, "{}", window(ended, &stalls, room)).expect("a string takes a line");
        }
        text
    })
}

/// The three lines, checked to come in their order under their keys.
fn lines(text: &str) -> [Measure; 3] {
    let measures = load(text, NOW);
    assert_eq!(
        measures.each_ref().map(|m| m.key.as_str()),
        [SLOWED, HELD, DRIVE],
        "the lines came in another order or under other keys"
    );
    measures
}

#[test]
fn the_machine_loaded_by_the_agents_alone_is_no_line_past() {
    // The agents wait on a drive with no room: io.cost holding them back,
    // as it is meant to.
    let busy = Room { used: 0.7, ..ROOMY };
    let text = hour(60, |_| (QUIET.to_vec(), Some(busy)));
    let [slowed, held, drive] = lines(&text);
    for m in [&slowed, &held, &drive] {
        assert!(
            m.target.is_some() && m.past().is_none(),
            "the agents waiting behind Joel read as a line past: {m:?}"
        );
    }
    assert_eq!(
        held.behind,
        ["720 s waited on the disk, 0 s of it with room"],
        "the agents' waiting wasn't read"
    );
    assert_eq!(
        [slowed.class, held.class, drive.class],
        [Class::Apps, Class::Ship, Class::Apps],
        "the agents' held work was filed with Joel's apps, or his lines away from them"
    );
    assert_eq!(
        drive.behind,
        [
            "60 of 60 minutes busy enough to tell, 1000 reads or more",
            "0 slow, slowest 0.8 ms a read"
        ],
        "the drive's minutes weren't said"
    );
}

#[test]
fn each_minute_joel_waited_past_2_percent_counts_once_naming_each_wait() {
    // His apps wait 3% for a CPU in minutes 0 to 11, 5% in minute 5; his
    // desktop waits 4% on the disk in minutes 10 to 12, so two overlap.
    let text = hour(60, |minute| {
        let mut stalls = QUIET.to_vec();
        if minute < 12 {
            stalls[0].1 = if minute == 5 { 5.0 } else { 3.0 };
        }
        if (10..13).contains(&minute) {
            stalls[1].3 = 4.0;
        }
        (stalls, Some(ROOMY))
    });
    let [slowed, ..] = lines(&text);
    assert_eq!(
        slowed.now, 13.0,
        "minutes past 2% weren't counted once each: {slowed:?}"
    );
    assert_eq!(
        slowed.behind,
        [
            "his apps waiting for a CPU over 2%: 12 min, worst 5% at 23:05Z",
            "his desktop waiting on the disk over 2%: 3 min, worst 4% at 23:10Z",
        ],
        "the waits past weren't each named, most minutes first, with the first minute \
         each was at its worst"
    );
}

#[test]
fn a_minute_is_judged_by_its_windows_average_not_its_worst() {
    // One window of six at 9% averages under 2%; two at 9% average over.
    let mut text = String::new();
    for minute in 0..60 {
        for tick in 1..=6 {
            let ended = NOW - 3600 + minute * 60 + tick * 10 - 1;
            let mut stalls = QUIET.to_vec();
            if tick <= 1 + i64::from(minute == 0) {
                stalls[0].1 = 9.0;
            }
            writeln!(text, "{}", window(ended, &stalls, Some(ROOMY))).expect("a line");
        }
    }
    let [slowed, ..] = lines(&text);
    assert_eq!(
        slowed.now, 1.0,
        "a minute was judged by more than its average: {slowed:?}"
    );
}

#[test]
fn the_work_s_waiting_is_held_with_room_only_while_the_drive_had_it() {
    // The agents' commands wait 10% of the time all hour, every part of
    // it. The drive has room in minutes 0 to 14 only, while work other
    // sessions wait on waits 10% more: in 15 to 29 io.cost slows it, and
    // after that it's over half used, while Nix's builds wait 20% more and
    // the agents' timed work 35%. Joel's own work waits on the disk too,
    // his terminal's beside the agents' commands in jobs.slice and his
    // daemons, and the agents' pi only for a CPU, which isn't judged. By
    // its time, 180 s of 1440 waited with room: 12.5%, where a mean of the
    // minutes' shares would say 25.
    let text = hour(60, |minute| {
        let mut stalls = QUIET.to_vec();
        stalls[2].3 = 20.0;
        stalls[3].3 = 0.0;
        stalls.push(("jobs", 0.0, 0.0, 100.0));
        stalls.push(("background", 50.0, 0.0, 60.0));
        let mut room = ROOMY;
        if minute < 15 {
            stalls.push(("shared", 0.0, 0.0, 20.0));
        } else if minute < 30 {
            room.vrate = 80.0;
        } else {
            room.used = 0.6;
            stalls.push(("build", 0.0, 0.0, 40.0));
            stalls.push(("jobs-timed", 0.0, 0.0, 70.0));
        }
        (stalls, Some(room))
    });
    let [_, held, _] = lines(&text);
    assert_eq!(
        held.now, 12.5,
        "the share held with room was misjudged: {held:?}"
    );
    assert_eq!(
        held.behind,
        ["1440 s waited on the disk, 180 s of it with room"],
        "how long the work waited wasn't said"
    );
    let held_all_hour = hour(60, |_| {
        let mut stalls = QUIET.to_vec();
        stalls[2].3 = 20.0;
        (stalls, Some(ROOMY))
    });
    let [_, held, _] = lines(&held_all_hour);
    assert_eq!(
        (held.now, held.past()),
        (100.0, Some(4.0)),
        "work held while the drive had room all hour wasn't past"
    );
}

#[test]
fn waiting_under_a_minute_is_unread_and_over_it_judged() {
    // The agents' commands alone wait on the disk all hour, all of it
    // with room: 1.6% of the time is 57.6 s, under the minute, and 1.7%
    // is 61.2 s, over it.
    let held_at = |some: f64| {
        let text = hour(60, |_| {
            let mut stalls = QUIET.to_vec();
            stalls[2].3 = some;
            stalls[3].3 = 0.0;
            (stalls, Some(ROOMY))
        });
        let [_, held, _] = lines(&text);
        held
    };
    let under = held_at(3.2);
    assert_eq!(
        (under.target, under.past()),
        (None, None),
        "under a minute's waiting was judged, past or back within: {under:?}"
    );
    assert!(
        under
            .says
            .ends_with("unread: 57.6 s waited on the disk, too little to tell under 60 s"),
        "it didn't say why it was unread: {}",
        under.says
    );
    assert_eq!(
        under.behind,
        ["57.6 s waited on the disk, 57.6 s of it with room"],
        "how long the work waited wasn't said"
    );
    let over = held_at(3.4);
    assert_eq!(
        (over.now, over.target),
        (100.0, Some(20.0)),
        "over a minute's waiting wasn't judged: {over:?}"
    );
}

#[test]
fn an_hour_with_no_busy_minute_is_the_drive_unread() {
    let text = hour(60, |_| {
        let quiet = Room {
            reads: 100,
            read_ms: 900,
            ..ROOMY
        };
        (QUIET.to_vec(), Some(quiet))
    });
    let [_, _, drive] = lines(&text);
    assert_eq!(
        (drive.target, drive.past()),
        (None, None),
        "an idle hour judged the drive: {drive:?}"
    );
    assert!(
        drive
            .says
            .ends_with("unread: no minute busy enough to tell, 1000 reads or more"),
        "it didn't say why it was unread: {}",
        drive.says
    );
}

#[test]
fn his_apps_are_read_from_his_own_units_where_lag_watch_keeps_them() {
    // The slice waits 5% for a CPU, all of it the hourly test call: his
    // own units' stall reads none of it. A window kept before lag-watch
    // wrote his own units' reads the slice's.
    let text = hour(60, |minute| {
        let mut stalls = QUIET.to_vec();
        stalls[0] = ("app", 5.0, 0.0, 0.0);
        if minute >= 30 {
            stalls.push((HIS_APPS, 0.5, 0.0, 0.0));
        }
        (stalls, Some(ROOMY))
    });
    let [slowed, ..] = lines(&text);
    assert_eq!(
        (slowed.now, slowed.behind.first().map(String::as_str)),
        (
            30.0,
            Some("his apps waiting for a CPU over 2%: 30 min, worst 5% at 23:00Z")
        ),
        "his apps weren't read from his own units where kept, or from the slice where not"
    );
}

#[test]
fn each_of_joel_s_waits_is_read_from_some_of_him_waiting() {
    // Each wait alone at 3% of some and 1.5% of all: past 2% only when
    // some is read.
    for (i, (group, field, said)) in HIS.iter().enumerate() {
        let text = hour(60, |_| {
            let mut stalls = QUIET.to_vec();
            stalls[0] = ("app", 0.0, 0.0, 0.0);
            stalls[1] = ("session", 0.0, 0.0, 0.0);
            let at = usize::from(*group == "session");
            match i % 3 {
                0 => stalls[at].1 = 3.0,
                1 => stalls[at].2 = 3.0,
                _ => stalls[at].3 = 3.0,
            }
            (stalls, Some(ROOMY))
        });
        let [slowed, ..] = lines(&text);
        assert_eq!(
            (slowed.now, slowed.behind.first().map(String::as_str)),
            (
                60.0,
                Some(format!("{said} over 2%: 60 min, worst 3% at 23:00Z").as_str())
            ),
            "{group}'s {field} wasn't read from some of it waiting"
        );
    }
}

#[test]
fn the_work_held_with_room_past_its_target_is_asked_of_its_owner() {
    let text = hour(60, |_| (QUIET.to_vec(), Some(ROOMY)));
    let [_, held, _] = lines(&text);
    assert!(held.past().is_some(), "the work held all hour wasn't past");
    let mut ledger = Vec::new();
    let told = crate::hour::owing::file(&mut ledger, &[held], "2026-11-30", NOW);
    let key = format!("hour:{HELD}");
    assert!(
        ledger
            .iter()
            .any(|e| e.open && e.key == key && e.owner.as_deref() == Some(HELD_OWNER)),
        "the held line wasn't filed as its owner's: {ledger:?}"
    );
    assert!(
        told.iter().any(|(who, _)| who == HELD_OWNER),
        "its owner wasn't asked: {told:?}"
    );
    // A quiet night after it neither closes the ask nor marks it back,
    // which would let it go late to nobody.
    // Its waiting fell while io.cost slowed the drive, so without the
    // floor it would read 0% held, back within.
    let quiet = hour(60, |_| {
        let mut stalls = QUIET.to_vec();
        stalls[3].3 = 0.2;
        let paced = Room {
            vrate: 80.0,
            ..ROOMY
        };
        (stalls, Some(paced))
    });
    let [_, held, _] = lines(&quiet);
    crate::hour::owing::file(&mut ledger, &[held], "2026-11-30", NOW + 3600);
    assert!(
        ledger
            .iter()
            .any(|e| e.open && e.key == key && e.back.is_none()),
        "a quiet hour took the owner's ask as back within: {ledger:?}"
    );
}

#[test]
fn a_busy_minute_reading_over_3_ms_is_slow_and_a_quiet_one_is_no_witness() {
    // Minutes 0 to 2 read at 4 ms on 1,200 reads a window; minute 3 at
    // 9 ms on 100 a window, too few to tell; the rest at the usual 0.8.
    let text = hour(60, |minute| {
        let room = match minute {
            0..3 => Room {
                read_ms: 4_800,
                ..ROOMY
            },
            3 => Room {
                reads: 100,
                read_ms: 900,
                ..ROOMY
            },
            _ => ROOMY,
        };
        (QUIET.to_vec(), Some(room))
    });
    let [_, _, drive] = lines(&text);
    assert_eq!(
        drive.now,
        3.0 / 59.0 * 100.0,
        "the slow minutes' share of the busy ones was miscounted: {drive:?}"
    );
    assert!(drive.past().is_some(), "3 slow of 59 busy weren't past 5%");
    assert_eq!(
        drive.behind,
        [
            "59 of 60 minutes busy enough to tell, 1000 reads or more",
            "3 slow, slowest 4 ms a read"
        ],
        "the drive's busy and slow minutes or its slowest weren't said"
    );
}

/// The drive over an hour with `busy` minutes busy enough to tell, the
/// first `slow` of them reading at 4 ms, and the rest of the hour quiet.
fn drive_over(busy: i64, slow: i64) -> Measure {
    let text = hour(60, |minute| {
        let room = if minute < slow {
            Room {
                read_ms: 4_800,
                ..ROOMY
            }
        } else if minute < busy {
            ROOMY
        } else {
            Room {
                reads: 100,
                read_ms: 80,
                ..ROOMY
            }
        };
        (QUIET.to_vec(), Some(room))
    });
    let [_, _, drive] = lines(&text);
    drive
}

#[test]
fn the_drive_is_past_when_over_a_twentieth_of_its_busy_minutes_and_two_are_slow() {
    // 16V6F4's cases, 30 November: over 60 busy minutes 3 slow stay
    // within and 4 are past; two slow of two busy are past. One slow
    // minute of 40 busy is within, a share it can't pass alone, and of 20
    // busy it reads exactly the target, within, the edge the floor turns
    // on.
    let judged = [
        (60, 3, 5.0, false),
        (60, 4, 4.0 / 60.0 * 100.0, true),
        (2, 2, 100.0, true),
        (40, 1, 2.5, false),
        (20, 1, 5.0, false),
    ];
    for (busy, slow, now, past) in judged {
        let drive = drive_over(busy, slow);
        assert_eq!(
            (drive.now, drive.target, drive.past().is_some()),
            (now, Some(DRIVE_TARGET), past),
            "{slow} slow of {busy} busy judged wrongly: {drive:?}"
        );
    }
    // A single slow minute among so few busy that it alone would pass is
    // unread: it never trips the line, nor closes an ask as back within.
    for busy in [1, 2, 19] {
        let lone = drive_over(busy, 1);
        assert_eq!(
            (lone.target, lone.past()),
            (None, None),
            "one slow minute of {busy} busy was judged: {lone:?}"
        );
        assert!(
            lone.says.ends_with(&format!(
                "unread: 1 slow of {busy} busy minutes, and one alone neither trips the line \
                 nor shows it back"
            )),
            "the card didn't say why the hour went unread: {}",
            lone.says
        );
    }
}

#[test]
fn an_hour_too_little_watched_or_missing_a_part_is_unread_never_passing() {
    let half = hour(30, |_| (QUIET.to_vec(), Some(ROOMY)));
    let older = hour(60, |_| (QUIET.to_vec(), None));
    let work = "the drive io.cost paces and the agents' work read in 0 of 60 minutes";
    for (text, line, why) in [
        (half.as_str(), 0, "30 of 60 minutes watched by lag-watch"),
        ("", 2, "0 of 60 minutes watched by lag-watch"),
        (older.as_str(), 1, work),
        (
            older.as_str(),
            2,
            "the drive io.cost paces read in 0 of 60 minutes",
        ),
    ] {
        let m = &lines(text)[line];
        assert_eq!(m.target, None, "an hour short of {why} was judged: {m:?}");
        assert!(
            m.says.ends_with(why),
            "an unread hour didn't say why: {}",
            m.says
        );
    }
    let [slowed, ..] = lines(&older);
    assert_eq!(
        slowed.target,
        Some(SLOWED_TARGET),
        "Joel's waits went unjudged for want of the drive"
    );
}

#[test]
fn the_agents_waiting_with_no_command_running_is_judged() {
    // No command runs all hour, so jobs-work.slice has no cgroup and
    // lag-watch writes no row for it, while pi waits 20% on the disk.
    let text = hour(60, |_| {
        let mut stalls = QUIET.to_vec();
        stalls.remove(2);
        (stalls, Some(ROOMY))
    });
    let [_, held, _] = lines(&text);
    assert_eq!(
        (held.now, held.target),
        (100.0, Some(HELD_TARGET)),
        "the agents' waiting went unjudged for want of a command: {held:?}"
    );
}

#[test]
fn windows_outside_the_hour_or_not_windows_are_left_out() {
    let mut text = hour(60, |_| (QUIET.to_vec(), Some(ROOMY)));
    let mut loaded = QUIET.to_vec();
    loaded[0].1 = 90.0;
    for ended in [NOW - 3600, NOW + 10] {
        writeln!(text, "{}", window(ended, &loaded, Some(ROOMY))).expect("a line");
    }
    text.push_str("not a window\n{\"ended\": \"soon\"}\n");
    let [slowed, ..] = lines(&text);
    assert_eq!(
        (slowed.now, slowed.target),
        (0.0, Some(0.0)),
        "a window outside the hour, or a line not one, was judged: {slowed:?}"
    );
}
