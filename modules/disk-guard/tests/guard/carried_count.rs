//! What a guard journals of the scratch a carry's marks hold: a line
//! of its own with the quests, their bytes and the oldest mark's age,
//! and in the survey's line the marks over fourteen days old and the
//! handovers that couldn't be read. Each case steps a guard at a wall
//! time it gives, against marks dated from it.

use crate::carried::dated;
use crate::daemon::{CALM, Home, wall};
use crate::discover::{dir, file};
use crate::parked::{going, left_lately};
use crate::survey::{DAY, written_ago};
use disk_guard::config::Config;
use std::fs;
use std::path::{Path, PathBuf};

/// `config` watching no source but `home`'s workspaces, by the name its
/// node recorded.
fn watching(home: &Home, mut config: Config) -> Config {
    let source = format!(
        r#"{{ "kind": "workspaces", "path": "{0}/workspaces", "quests": "{0}/quests",
              "sessions": "{0}/sessions", "machine": "{0}/machine" }}"#,
        home.root.display()
    );
    config.sources.clear();
    config.sources.insert(
        "workspaces".to_owned(),
        serde_json::from_str(&source).unwrap(),
    );
    config
}

/// The lines `home`'s journal holds of surveys, and those of what a
/// carry's marks hold.
fn said(home: &Home) -> [Vec<serde_json::Value>; 2] {
    ["survey", "carried"].map(|event| {
        let lines = home.journal().into_iter();
        lines.filter(|line| line["event"] == event).collect()
    })
}

/// A tick at the wall time `at`, `hours` into a boot.
fn tick_at(at: f64, hours: f64) -> disk_guard::clock::Tick {
    disk_guard::clock::Tick {
        wall: at,
        monotonic: hours * 3600.0,
        ..crate::daemon::tick()
    }
}

/// What a guard of `home`, its disk healthy, journals of the survey its
/// first step makes, at the wall time `at`.
fn journalled(home: &Home, at: f64) -> [Vec<serde_json::Value>; 2] {
    let mut guard = home.guard(watching(home, home.config("0%", "0%")));
    guard.step(&tick_at(at, 1.0), &CALM).unwrap();
    said(home)
}

/// A home whose node recorded `machine` as its name, with a quest at
/// work for each of `marks`, nobody working it here: what it left
/// lately, and in its folder of handovers the file named, written so
/// many days before `at`. With it, each file.
fn carried_from(machine: &str, at: f64, marks: &[(&str, &str, f64)]) -> (Home, Vec<PathBuf>) {
    let home = Home::new();
    for folder in ["quests", "workspaces", "sessions"] {
        dir(&home.root.join(folder));
    }
    file(&home.root.join("machine"), machine);
    let lay = |(id, mark, days): &(&str, &str, f64)| {
        going(&home.root.join("quests"), id);
        let workspace = dir(&home.root.join("workspaces").join(id));
        left_lately(&workspace);
        let mark = workspace.join("handover").join(mark);
        file(&mark, "");
        dated(&mark, at - days * DAY);
        mark
    };
    let laid = marks.iter().map(lay).collect();
    (home, laid)
}

// The scratch a carry's mark holds is counted, where it was space with
// no name: a survey journals, in a line of its own, how many quests
// its marks hold and how long before it the oldest mark was written,
// wherever that mark comes among its quest's; and the survey's own
// line counts the marks over fourteen days old and names the first
// three by their paths, each holding as any does, and is written for
// them though the survey walked nothing. A mark fourteen days old to
// the second isn't among them. A quest marked in another machine's
// folder alone, or by no mark, isn't counted; where none is, no line is
// written, and where one is and none is old, the survey's isn't.
#[test]
fn a_survey_journals_what_a_carrys_marks_hold_and_names_a_mark_over_fourteen_days_old() {
    let at = crate::whole(wall());
    let unheld = [
        ("QEST-20200101-AWAYAA", "away/s-3.going", 20.0),
        ("QEST-20200101-NOMARK", "home/s-4.started", 20.0),
    ];
    let lately = [
        ("QEST-20200101-HELDAA", "home/s-1.going", 3.0),
        ("QEST-20200101-HELDAA", "home/s-9.going", 14.0),
    ];
    let old =
        ["s-5.going", "s-2.done.json", "s-7.going", "s-6.going"].map(|mark| format!("home/{mark}"));
    let mut laid = vec![lately[0], lately[1], unheld[0], unheld[1]];
    for (mark, days) in old.iter().zip([15.0, 18.0, 16.0, 17.0]) {
        laid.push(("QEST-20200101-OLDMRK", mark.as_str(), days));
    }
    let (home, marks) = carried_from("home\n", at, &laid);
    let [surveys, carried] = journalled(&home, at);
    let [none_old, one] = journalled(&carried_from("home\n", at, &lately).0, at);
    let [unsaid, none] = journalled(&carried_from("home\n", at, &unheld).0, at);
    assert_eq!(
        (
            (
                carried.len(),
                &carried[0]["quests"],
                &carried[0]["oldest_seconds"]
            ),
            (one.len(), &one[0]["quests"], &one[0]["oldest_seconds"]),
            [none_old.len(), unsaid.len(), none.len()],
        ),
        (
            (1, &serde_json::json!(2), &serde_json::json!(18.0 * DAY)),
            (1, &serde_json::json!(1), &serde_json::json!(14.0 * DAY)),
            [0; 3],
        ),
        "one line of two quests held, the oldest mark eighteen days old; one of one \
         quest, its oldest fourteen; and no survey's line where no mark is over \
         fourteen days old, nor any line where none holds: {carried:?} {one:?} \
         {none_old:?} {unsaid:?} {none:?}"
    );
    let first = [&marks[5], &marks[4], &marks[7]].map(|mark| mark.display().to_string());
    assert_eq!(
        (
            &surveys[0]["carried_old"],
            &surveys[0]["carried_old_first"],
            &surveys[0]["carried_untold"],
            &carried[0]["any_folder"],
            &carried[0]["unsized"],
        ),
        (
            &serde_json::json!(4),
            &serde_json::json!(first),
            &serde_json::Value::Null,
            &serde_json::Value::Null,
            &serde_json::Value::Null,
        ),
        "the survey's line counts the four marks over fourteen days old, names the \
         first three by their paths and nothing unread, and the line of what marks \
         hold says no machine's folder held and nothing unsized: {surveys:?} {carried:?}"
    );
}

// What a mark holds is what its quest keeps beside its `tmp/`, every
// entry of it, and no more: what lies in `tmp/` goes by its own rule
// and the handover is the carry's, so neither is among the bytes.
#[test]
fn the_bytes_a_carrys_marks_hold_are_all_that_lies_beside_tmp_and_nothing_in_it() {
    let at = crate::whole(wall());
    let mark = [("QEST-20200101-HELDAA", "home/s-1.going", 3.0)];
    let bytes = [0, 1, 2].map(|more| {
        let (home, marks) = carried_from("home\n", at, &mark);
        let workspace = home.root.join("workspaces").join(mark[0].0);
        if more > 0 {
            file(&workspace.join("data/big.bin"), &"x".repeat(65_536));
        }
        if more > 1 {
            file(&workspace.join("tmp/huge.bin"), &"x".repeat(1 << 20));
            file(&marks[0].with_file_name("notes.bin"), &"x".repeat(65_536));
        }
        let [_, carried] = journalled(&home, at);
        carried[0]["bytes"].as_u64().unwrap()
    });
    assert!(
        bytes[0] > 0 && bytes[1] >= bytes[0] + 65_536 && bytes[2] == bytes[1],
        "what one quest's mark holds, with a lab beside its tmp/, then 64 KiB more \
         beside it, then a megabyte in its tmp/ and 64 KiB in its handover: {bytes:?}"
    );
}

// What a mark holds is counted apart from what the survey offers: a
// file a held quest shares with one that gives its own up is among
// the bytes of both, whichever of the two the survey comes to first,
// so nothing is offered as smaller for a quest beside it being held.
#[test]
fn what_a_mark_holds_takes_nothing_from_the_size_of_an_offer_that_shares_it() {
    let at = crate::whole(wall());
    let laid = [
        ("QEST-20200101-HELDAA", "home/s-1.going", 3.0),
        ("QEST-20200101-NOMARK", "home/s-4.started", 3.0),
    ];
    let (home, _) = carried_from("home\n", at, &laid);
    let [held, gives] = [laid[0].0, laid[1].0].map(|id| home.root.join("workspaces").join(id));
    let shared = held.join("data/big.bin");
    file(&shared, &"x".repeat(65_536));
    fs::hard_link(&shared, gives.join("lab/big.bin")).unwrap();
    for old in [shared, gives.join("lab")] {
        written_ago(&old, 8.0 * DAY);
    }
    let mut config = watching(&home, home.config("30%", "40%"));
    config.bands.nearly_full = disk_guard::units::Size::Percent(20.0);
    let mut guard = home.guard(config);
    for (step, free) in [(1.0, 50), (8.0, 5)] {
        let free = crate::giving_way_steps::room(free);
        guard.measure_with(std::sync::Arc::new(move |_| Ok(free)));
        let tick = tick_at(at + step * 3600.0, step);
        guard.step(&tick, &CALM).unwrap();
    }
    let [_, carried] = said(&home);
    let journal = home.journal();
    let taken = journal
        .iter()
        .filter(|line| line["event"] == "action" && line["outcome"] == "reclaimed")
        .filter_map(|line| line["size"].as_u64())
        .max();
    let held = carried[0]["bytes"].as_u64();
    assert!(
        held >= Some(65_536) && taken >= Some(65_536),
        "the bytes one quest's mark holds, {held:?}, and the largest size taken from the \
         quest beside it once the disk is nearly full, {taken:?}, each with the 64 KiB \
         file the two share: {journal:?}"
    );
}

// What marks hold stands for as long as they do, and a survey comes
// many times a day: the line is written when it isn't what was last
// said, and once more when the marks are gone, saying none, or the
// last line would stand as the answer.
#[test]
fn what_a_carrys_marks_hold_is_said_once_and_again_only_as_it_changes() {
    let at = crate::whole(wall());
    let mark = [("QEST-20200101-HELDAA", "home/s-1.going", 20.0)];
    let (home, marks) = carried_from("home\n", at, &mark);
    let mut guard = home.guard(watching(&home, home.config("0%", "0%")));
    let mut lines = Vec::new();
    for (hours, gone) in [(1.0, false), (8.0, false), (15.0, true), (22.0, true)] {
        if gone {
            let _ = fs::remove_file(&marks[0]);
        }
        guard
            .step(&tick_at(at + hours * 3600.0, hours), &CALM)
            .unwrap();
        let [surveys, carried] = said(&home);
        lines.push((
            surveys.len(),
            carried.len(),
            carried.last().map(|line| line["quests"].clone()),
        ));
    }
    let (one, none) = (Some(serde_json::json!(1)), Some(serde_json::json!(0)));
    assert_eq!(
        lines,
        [
            (1, 1, one.clone()),
            (1, 1, one),
            (1, 2, none.clone()),
            (1, 2, none)
        ],
        "the survey's lines and the lines of what marks hold after each of four \
         surveys, the mark gone before the third: said at the first, not again at \
         the second, none held said at the third, and nothing at the fourth"
    );
}

// A survey for a pass that presses has that pass waiting on it, and
// what a mark holds is nothing the pass can take: what no survey has
// sized is left unwalked there and said as not yet sized. What one
// did size stays known through the surveys of a pressed disk, so the
// line isn't said again. A mark dated ahead of the survey, as one
// written while it walks is, is no time old.
#[test]
fn what_a_mark_holds_is_left_unsized_by_a_survey_a_pass_presses() {
    let at = crate::whole(wall());
    let mark = [("QEST-20200101-HELDAA", "home/s-1.going", -1.0)];
    let lines = [[5, 5, 5], [50, 5, 5]].map(|room| {
        let (home, _) = carried_from("home\n", at, &mark);
        let mut config = watching(&home, home.config("30%", "40%"));
        config.bands.nearly_full = disk_guard::units::Size::Percent(20.0);
        let mut guard = home.guard(config);
        for (step, free) in [1.0, 8.0, 15.0].into_iter().zip(room) {
            let free = crate::giving_way_steps::room(free);
            guard.measure_with(std::sync::Arc::new(move |_| Ok(free)));
            let tick = tick_at(at + step * 3600.0, step);
            guard.step(&tick, &CALM).unwrap();
        }
        let [_, carried] = said(&home);
        let sized = carried[0]["bytes"].as_u64().is_some_and(|bytes| bytes > 0);
        let first = (
            sized,
            carried[0]["unsized"].clone(),
            carried[0]["oldest_seconds"].clone(),
        );
        (carried.len(), first)
    });
    let none = serde_json::Value::Null;
    assert_eq!(
        lines,
        [
            (1, (false, serde_json::json!(1), serde_json::json!(0.0))),
            (1, (true, none, serde_json::json!(0.0))),
        ],
        "the lines of what one quest's mark holds, and the first of them, over three \
         surveys: of a disk nearly full throughout, its one entry beside tmp/ never \
         sized; and of one with room at the first and nearly full after, sized then \
         and known since"
    );
}

// What can't be read holds as a mark does, and is said: the survey's
// line counts and names it. Where the machine's names can't be told a
// mark in any machine's folder holds, and the line of what marks hold
// says so, since a mark that another machine's carry left is then
// among them.
#[test]
fn a_survey_names_a_handover_it_couldnt_read_and_says_when_any_machines_folder_held() {
    use std::os::unix::fs::PermissionsExt;
    // Root reads whatever the mode says, so this shows nothing as root.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let at = crate::whole(wall());
    for (machine, any) in [("home\n", false), ("no name\n", true)] {
        let laid = [
            ("QEST-20200101-SHUTAA", "home/s-1.started", 1.0),
            ("QEST-20200101-AWAYAA", "away/s-2.going", 1.0),
        ];
        let (home, marks) = carried_from(machine, at, &laid);
        let many = home.root.join("workspaces/QEST-20200101-MANYAA");
        going(&home.root.join("quests"), "QEST-20200101-MANYAA");
        let others = ["b", "a", "c"].map(|machine| dir(&many.join("handover").join(machine)));
        let handover = marks[0].parent().and_then(Path::parent).unwrap().to_owned();
        let shut = [&others[0], &others[1], &others[2], &handover];
        let mode = |mode: u32| {
            for folder in shut {
                fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
            }
        };
        mode(0o000);
        let [surveys, carried] = journalled(&home, at);
        mode(0o755);
        let named = if any {
            vec![&others[1], &others[0], &others[2]]
        } else {
            vec![&handover]
        };
        let named: Vec<_> = named
            .iter()
            .map(|folder| folder.display().to_string())
            .collect();
        assert_eq!(
            (
                &surveys[0]["carried_untold"],
                &surveys[0]["carried_untold_first"],
                &carried[0]["quests"],
                carried[0]["any_folder"].as_bool(),
            ),
            (
                &serde_json::json!(if any { 4 } else { 1 }),
                &serde_json::json!(named),
                &serde_json::json!(if any { 3 } else { 1 }),
                any.then_some(true),
            ),
            "with the machine recorded as {machine:?}, a folder of handovers shut to \
             all is counted and named, and a mark in another machine's folder, or \
             another machine's folder that won't list, holds only where this one's \
             names can't be told, the first three unread named by their paths: \
             {surveys:?} {carried:?}"
        );
    }
}
