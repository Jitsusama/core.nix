//! A node's look at what it would stop or start, in cases: when it
//! is the one to act, which records it judges, what its line says,
//! how its log is told that it stood back and how seldom, what word
//! has it look, how its lines are kept, and what its log and its
//! machine's record are told as the word comes and goes.

use std::os::unix::fs::PermissionsExt;

use serde_json::json;

use super::*;
use crate::balance::{Act, HELD_FROM, MEASURES, Pack, Verdict};
use crate::facts::{Heard, Machine, Sources, measure};

/// The time of a look made `minute` minutes after three.
fn at(minute: u64) -> String {
    format!("2026-12-15T15:{minute:02}:00Z")
}

/// The instant of a look made `minute` minutes after three.
fn when(minute: u64) -> Timestamp {
    at(minute).parse().expect("a time")
}

/// The machine `name` as a store holds it, a link having spoken of
/// it this run, its node saying it last looked at `looked` minutes
/// after three, or saying no such word.
fn machine(name: &str, looked: Option<u64>) -> Machine {
    let mut machine = measure(name, &Sources::nowhere());
    machine.heard = Heard::ThisRun;
    machine.stops_and_starts = looked.map(|minute| StopsAndStarts {
        looked: when(minute),
    });
    machine
}

/// The realm's balance read `minute` minutes after three, of a pack
/// that says `verdict`, or of no pack.
fn read(verdict: Option<Verdict>, minute: u64) -> Reading {
    Reading {
        measures: MEASURES.to_owned(),
        at: at(minute),
        machines: Vec::new(),
        imbalance: None,
        paid: None,
        pack: verdict.map(|verdict| {
            Box::new(Pack {
                machines: 2,
                verdict: Some(verdict),
                ..Pack::default()
            })
        }),
        flags: Vec::new(),
        held: None,
    }
}

/// What `skiff`'s node finds at a look a minute apart for each of
/// `looks`, the machines its store holds then, from `began`.
fn looked(looks: &[Vec<Machine>], began: Instant) -> Vec<(Line, Option<String>)> {
    let mut looking = Looking::default();
    (looks.iter().zip(0_u64..))
        .map(|(machines, minute)| {
            let now = began + LOOKS_EVERY * u32::try_from(minute).expect("a few looks");
            looking.look("skiff", machines, read(None, minute), now)
        })
        .collect()
}

// A node that hears no other is the one to act at its first look,
// and its line says whose it is and the word it looked by, so no
// reader takes a dry line for an act or one node's line for
// another's.
#[test]
fn a_node_alone_is_the_one_to_act_and_its_line_says_it_asked_nothing() {
    let found = looked(&[vec![machine("skiff", Some(0))]], Instant::now());
    let (line, said) = &found[0];
    assert_eq!(
        serde_json::to_value(line).expect("a line"),
        json!({"at": at(0), "machine": "skiff", "word": "dry", "acts": true}),
        "the line of a node alone"
    );
    assert_eq!(*said, None, "it stood back from nothing");
}

// A machine met and not yet seen to change keeps the node from
// acting, and the node's log is told at once, naming it: a node that
// acts on nothing with no word of why reads as one that is broken.
#[test]
fn a_node_that_meets_another_stands_back_and_its_log_names_it() {
    let both = vec![machine("skiff", Some(0)), machine("tern", Some(0))];
    let found = looked(&[both], Instant::now());
    let (line, said) = &found[0];
    assert!(!line.acts, "it acts beside a machine it can't judge yet");
    assert_eq!(line.unknown, ["tern"], "the machine that kept it");
    let said = said.as_deref().expect("a line of its log");
    assert!(
        said.contains("at 1 of its looks") && said.contains("tern at 1"),
        "the log isn't told which machine, or at how many looks: {said}"
    );
    assert!(
        !said.contains("skiff"),
        "its own name is among the unknown: {said}"
    );
}

// A machine whose record comes and goes is met anew each time, and
// so is each new machine: the log is told once in ten minutes
// whatever machines they are, each named with its looks, and past
// eight names the rest are counted.
#[test]
fn standing_back_is_said_once_in_ten_minutes_whatever_machines_they_are() {
    let looks: Vec<Vec<Machine>> = (0_u64..=10)
        .map(|minute| vec![machine(&format!("heron{minute:02}"), Some(minute))])
        .collect();
    let found = looked(&looks, Instant::now());
    let said: Vec<Option<&str>> = found.iter().map(|(_, said)| said.as_deref()).collect();
    assert!(
        said[0].is_some_and(|said| said.contains("heron00 at 1")),
        "the first look it stood back at isn't said: {said:?}"
    );
    assert_eq!(
        said[1..10],
        [None; 9],
        "a line inside ten minutes of the last"
    );
    let last = said[10].expect("a line ten minutes on");
    assert!(
        last.contains("at 10 of its looks")
            && last.contains("heron01 at 1")
            && last.contains("heron08 at 1")
            && last.contains("2 more")
            && !last.contains("heron09"),
        "ten minutes on it doesn't count the looks, name eight and count the rest: {last}"
    );
    assert!(
        found.iter().all(|(line, _)| !line.acts),
        "it acted at a look with a machine unknown"
    );
}

// What it stood back at and hasn't said is said once ten minutes
// are over, though nothing is unknown by then: else the last looks
// of each wait would never reach the log.
#[test]
fn a_look_with_none_unknown_says_what_is_left_unsaid() {
    let met = |tern: u64| vec![machine("skiff", Some(0)), machine("tern", Some(tern))];
    let mut looks = vec![met(0), met(0)];
    looks.extend((2..=10).map(met));
    let found = looked(&looks, Instant::now());
    let said: Vec<Option<&str>> = found.iter().map(|(_, said)| said.as_deref()).collect();
    assert!(said[0].is_some(), "the first look isn't said");
    assert_eq!(said[1..10], [None; 9], "a line inside ten minutes");
    let last = said[10].expect("the look left unsaid");
    assert!(
        last.contains("at 1 of its looks") && last.contains("tern at 1"),
        "the one look left unsaid isn't what is said: {last}"
    );
    let (line, _) = &found[10];
    assert!(
        line.acts && line.unknown.is_empty(),
        "skiff, before tern by name, acts once tern is heard"
    );
}

// A node later by name than one it hears isn't the one to act, and
// that is no standing back: after the look it met the other at, its
// log is told nothing of it at any look, the one ten minutes on
// among them, where a line of looks wrongly counted would be due.
#[test]
fn a_node_later_by_name_than_one_it_hears_says_nothing_of_it() {
    let met = |heron: u64| vec![machine("skiff", Some(0)), machine("heron", Some(heron))];
    let mut looks = vec![met(0)];
    looks.extend((1..=11).map(met));
    let found = looked(&looks, Instant::now());
    let said: Vec<Option<&str>> = found.iter().map(|(_, said)| said.as_deref()).collect();
    assert_eq!(
        said[1..],
        [None; 11],
        "a line of a look it didn't stand back at"
    );
    let (line, _) = &found[11];
    assert_eq!(
        serde_json::to_value(line).expect("a line"),
        json!({"at": at(11), "machine": "skiff", "word": "dry", "acts": false}),
        "the line of a node that isn't the one, heron being before it by name"
    );
}

// Two records under one name are judged as one: taken one after the
// other, the second would be met anew at every look, and the node
// would stand back for good on a machine it has heard change.
#[test]
fn two_records_under_one_name_are_judged_as_one() {
    let twice = |tern: u64| {
        vec![
            machine("skiff", Some(0)),
            machine("tern", Some(tern)),
            machine("tern", Some(tern)),
        ]
    };
    let looks: Vec<Vec<Machine>> = (0..=3).map(twice).collect();
    let found = looked(&looks, Instant::now());
    let (line, _) = &found[3];
    assert!(
        line.acts && line.unknown.is_empty(),
        "tern, heard to change, is unknown still: {line:?}"
    );
}

// A record no link spoke of since this node began is whatever was
// last written under its name, by a node since gone or by a session:
// it isn't judged, however early its name and however its word
// moves, so it neither keeps this node from acting nor has it stand
// back.
#[test]
fn a_record_no_link_spoke_of_this_run_is_not_judged() {
    let unheard = |minute: u64| {
        let mut heron = machine("heron", Some(minute));
        heron.heard = Heard::Unheard;
        vec![machine("skiff", Some(0)), heron]
    };
    let looks: Vec<Vec<Machine>> = (0..=3).map(unheard).collect();
    for (line, said) in looked(&looks, Instant::now()) {
        assert!(
            line.acts && line.unknown.is_empty() && said.is_none(),
            "a record unheard is judged: {line:?}, {said:?}"
        );
    }
}

// A record whose name could be no machine's isn't judged either: its
// name would go whole into the kept line and the log.
#[test]
fn a_record_whose_name_could_be_no_machines_is_not_judged() {
    let long = "a".repeat(4096);
    let named = vec![
        machine("skiff", Some(0)),
        machine(&long, Some(0)),
        machine("a tern", Some(0)),
    ];
    let found = looked(&[named], Instant::now());
    let (line, said) = &found[0];
    assert!(
        line.acts && line.unknown.is_empty() && said.is_none(),
        "a name no machine has is judged"
    );
}

// A kept line names eight of the machines unknown at its look and
// counts the rest, as the log's line does, so a line's length is
// bounded whatever the store holds.
#[test]
fn a_line_names_eight_of_the_unknown_and_counts_the_rest() {
    let mut many = vec![machine("skiff", Some(0))];
    many.extend((0..11).map(|heron| machine(&format!("heron{heron:02}"), Some(0))));
    let found = looked(&[many], Instant::now());
    let (line, _) = &found[0];
    assert_eq!(line.unknown.len(), 8, "the machines named");
    assert_eq!(
        serde_json::to_value(line).expect("a line")["unknown_more"],
        json!(3),
        "the machines counted"
    );
}

// The line says what the node's own watch would do by the verdict it
// holds over its looks, as a follower's line does: one more would
// start one at the look the watch first holds it, and not the look
// before.
#[test]
fn its_line_says_what_its_watch_would_do() {
    let mut looking = Looking::default();
    let began = Instant::now();
    let lines: Vec<Line> = (0_u64..)
        .take(HELD_FROM)
        .map(|minute| {
            let reading = read(Some(Verdict::OneMore), minute);
            let now = began + LOOKS_EVERY * u32::try_from(minute).expect("a few looks");
            looking.look("skiff", &[], reading, now).0
        })
        .collect();
    assert_eq!(
        lines[HELD_FROM - 2].would,
        None,
        "a start said before it is held"
    );
    let would = lines[HELD_FROM - 1]
        .would
        .as_ref()
        .expect("what it would do");
    let held = u64::try_from(HELD_FROM - 1).expect("a few looks");
    assert_eq!(
        (would.act, would.machine.as_deref(), would.since.as_str()),
        (Act::Start, None, at(held).as_str()),
        "one more held"
    );
}

// Only the word read whole has a node look: no folder and no file
// are no word, and any other word, a word with more beside it, one
// that isn't text, one its group may write and a folder in its place
// are a word not taken, so nothing half written, mistyped or laid by
// another turns it on.
#[test]
fn only_the_word_dry_read_whole_has_a_node_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = dir.path().join("stops-and-starts");
    let file = folder.join(WORD_FILE);
    assert_eq!(word(&folder), Word::None, "no folder");
    fs::create_dir(&folder).expect("the folder");
    assert_eq!(word(&folder), Word::None, "no word");
    fs::write(&file, "").expect("the word's file");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("its mode");
    for (said, on) in [
        ("dry", true),
        ("dry\n", true),
        ("", false),
        ("on", false),
        ("dry\n\n", false),
        (" dry", false),
        ("dry run", false),
        ("DRY", false),
    ] {
        fs::write(&file, said).expect("the word");
        let read = word(&folder);
        assert_eq!(read == Word::Dry, on, "the word {said:?}");
        assert!(
            on || matches!(read, Word::Untaken(_)),
            "the word {said:?} is {read:?}"
        );
    }
    fs::write(&file, [0xff, 0xfe]).expect("a word that isn't text");
    assert!(
        matches!(word(&folder), Word::Untaken(_)),
        "a word that isn't text"
    );
    fs::write(&file, "dry").expect("the word");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o664)).expect("its mode");
    assert!(
        matches!(word(&folder), Word::Untaken(why) if why.contains("may write")),
        "a word its group may write"
    );
    fs::remove_file(&file).expect("the word taken away");
    fs::create_dir(&file).expect("a folder in its place");
    assert!(
        matches!(word(&folder), Word::Untaken(_)),
        "a folder where the word goes"
    );
}

// Each look's line is appended to its day's file, which only this
// user reads, and making a day's file lets go of the days a
// fortnight before it. A line the day's bound has no room for is let
// go rather than written, a line after one cut short begins a line
// of its own, and a link where the day's file goes is written
// through by nothing.
#[test]
fn a_line_is_kept_in_its_days_file_until_the_day_is_full() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let line = |minute| Line {
        at: at(minute),
        machine: "skiff".to_owned(),
        word: DRY,
        acts: true,
        unknown: Vec::new(),
        unknown_more: 0,
        would: None,
    };
    let (gone, stays) = ("2026-11-30.jsonl", "2026-12-01.jsonl");
    for day in [gone, stays] {
        fs::write(dir.path().join(day), "\n").expect("an earlier day");
    }
    assert_eq!(keep(dir.path(), &line(0)).ok(), Some(true), "the first");
    assert_eq!(keep(dir.path(), &line(1)).ok(), Some(true), "the second");
    assert!(
        !dir.path().join(gone).exists() && dir.path().join(stays).exists(),
        "the day past a fortnight before isn't the one let go"
    );
    let file = dir.path().join("2026-12-15.jsonl");
    let mode = fs::metadata(&file).expect("the day's file").permissions();
    assert_eq!(mode.mode() & 0o777, 0o600, "who may read the day's file");
    let kept = fs::read_to_string(&file).expect("the day's file");
    let read: Vec<serde_json::Value> = (kept.lines())
        .map(|line| serde_json::from_str(line).expect("a line of JSON"))
        .collect();
    assert_eq!(
        read,
        [
            json!({"at": at(0), "machine": "skiff", "word": "dry", "acts": true}),
            json!({"at": at(1), "machine": "skiff", "word": "dry", "acts": true}),
        ],
        "the day's lines"
    );

    let short = usize::try_from(DAY_HOLDS).expect("a bound that fits") - 1;
    fs::write(&file, vec![b'\n'; short]).expect("a day a byte short of full");
    assert_eq!(
        keep(dir.path(), &line(2)).ok(),
        Some(false),
        "a line that would pass the bound"
    );
    assert_eq!(
        fs::metadata(&file).expect("the day's file").len(),
        DAY_HOLDS - 1,
        "a line was written across the bound"
    );

    fs::write(&file, "{\"at\":\"cut").expect("a line cut short");
    assert_eq!(keep(dir.path(), &line(3)).ok(), Some(true), "after a cut");
    let kept = fs::read_to_string(&file).expect("the day's file");
    let last = kept.lines().nth(1).expect("a line of its own");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(last).expect("a line of JSON")["at"],
        json!(at(3)),
        "the line after one cut short"
    );

    fs::remove_file(&file).expect("the day's file taken away");
    let elsewhere = dir.path().join("elsewhere");
    std::os::unix::fs::symlink(&elsewhere, &file).expect("a link in its place");
    assert!(
        keep(dir.path(), &line(4)).is_err() && !elsewhere.exists(),
        "a line is written through a link"
    );
    assert!(
        keep(&dir.path().join("gone"), &line(5)).is_err(),
        "a folder nobody laid is made by a line"
    );
}

// The word laid, unread at a look, taken away, laid by another and
// laid again: the node's log is told once at each change and never
// at a look between; its machine's record says when it looked only
// while it looks; a read that fails costs nothing it held; and what
// it held begins anew once the word has gone.
#[test]
fn its_log_and_its_record_are_told_as_the_word_comes_and_goes() {
    let folder = Path::new("/state/stops-and-starts");
    let mut looped = Looped::default();
    let said = |looped: &Looped| looped.slot.said().map(|said| said.looked);
    let (looking, told) = looped.take(folder, Word::None, when(0));
    assert!(looking.is_none() && told.is_none(), "off before any look");
    assert_eq!(said(&looped), None, "its record before any look");

    let (looking, begun) = looped.take(folder, Word::Dry, when(1));
    let begun = begun.expect("a line as it begins");
    assert!(
        begun.contains("looks each 60 s")
            && begun.contains("/state/stops-and-starts")
            && begun.contains("asks no machine and no provider anything"),
        "as it begins it doesn't say how often, by what word's folder and that it asks \
         nothing: {begun}"
    );
    let both = [machine("skiff", Some(0)), machine("tern", Some(0))];
    let first = Instant::now();
    let looking = looking.expect("it looks");
    let (line, _) = looking.look("skiff", &both, read(None, 1), first);
    assert_eq!(line.unknown, ["tern"], "tern, just met");
    assert_eq!(said(&looped), Some(when(1)), "its record as it looks");
    assert_eq!(
        looped.take(folder, Word::Dry, when(2)).1,
        None,
        "a line at a look between"
    );
    assert_eq!(said(&looped), Some(when(2)), "its record at the next look");

    let unread = || Word::Unread("too many open files".to_owned());
    let (looking, missed) = looped.take(folder, unread(), when(3));
    assert!(looking.is_none(), "it looks by a word it couldn't read");
    assert!(
        missed.is_some_and(|missed| {
            missed.contains("missed a look") && missed.contains("too many open files")
        }),
        "a look missed isn't said with why"
    );
    assert_eq!(
        looped.take(folder, unread(), when(4)).1,
        None,
        "the same again"
    );
    assert_eq!(
        said(&looped),
        Some(when(2)),
        "its record says the last look"
    );
    assert_eq!(
        looped.take(folder, Word::Dry, when(5)).1,
        None,
        "it begins anew after a read that failed"
    );

    let ended = looped.take(folder, Word::None, when(6)).1;
    let ended = ended.expect("a line as it looks no more");
    assert!(
        ended.contains("looks no more")
            && ended.ends_with("the word in /state/stops-and-starts reads dry no longer"),
        "as it ends it doesn't say that the word reads dry no longer: {ended}"
    );
    assert_eq!(said(&looped), None, "its record once the word is off");
    assert_eq!(
        looped.take(folder, Word::None, when(7)).1,
        None,
        "a line at a look while off"
    );
    let others = || Word::Untaken("its group or anyone may write it".to_owned());
    let untaken = looped.take(folder, others(), when(8)).1;
    assert!(
        untaken.is_some_and(|untaken| {
            untaken.contains("looks at nothing")
                && untaken.ends_with("isn't taken: its group or anyone may write it")
        }),
        "a word not taken isn't said with why"
    );
    assert_eq!(
        looped.take(folder, others(), when(9)).1,
        None,
        "the same again"
    );

    let (looking, begun) = looped.take(folder, Word::Dry, when(10));
    assert!(begun.is_some(), "no line as it begins again");
    let later = first + HEARD_WITHIN * 2;
    let looking = looking.expect("it looks again");
    let (line, stood) = looking.look("skiff", &both, read(None, 10), later);
    assert_eq!(
        line.unknown,
        ["tern"],
        "what it met before the word went is met anew"
    );
    assert!(
        stood.is_some_and(|stood| stood.contains("at 1 of its looks")),
        "its count of the looks it stood back at isn't begun anew"
    );
    let ended = looped.take(folder, others(), when(11)).1;
    assert!(
        ended.is_some_and(|ended| {
            ended.contains("looks no more")
                && ended.ends_with("reads dry no longer: its group or anyone may write it")
        }),
        "as it ends on a word not taken it doesn't say why"
    );
}

// Keeping a line that fails is said once as it fails, once more only
// where the reason changes, and once as it mends: never a line a
// look.
#[test]
fn its_log_is_told_of_keeping_only_as_it_fails_or_mends() {
    let mut looped = Looped::default();
    assert_eq!(looped.kept(Ok(true)), None, "a line kept");
    assert_eq!(
        looped.kept(Ok(false)).as_deref(),
        Some("what it would stop or start isn't kept: its day's file is full"),
        "the first line let go"
    );
    assert_eq!(looped.kept(Ok(false)), None, "the next let go");
    assert_eq!(
        looped.kept(Err("no such folder".to_owned())).as_deref(),
        Some("what it would stop or start isn't kept: no such folder"),
        "another reason"
    );
    assert_eq!(
        looped.kept(Err("no such folder".to_owned())),
        None,
        "the same reason again"
    );
    assert_eq!(
        looped.kept(Ok(true)).as_deref(),
        Some("what it would stop or start is kept again"),
        "as it mends"
    );
    assert_eq!(looped.kept(Ok(true)), None, "a line kept after");
}
