//! A node's look at what it would stop or start, in cases: when it
//! is the one to act, which records it judges, what its line says,
//! how its log is told that it stood back and how seldom, what word
//! has it look, how its lines are kept, and what its log and its
//! machine's record are told as the word comes and goes.

use std::os::unix::fs::PermissionsExt;

use serde_json::json;

use super::*;
use crate::balance::{Act, HELD_FROM, MEASURES, Pack, Verdict};
use crate::facts::{HEARD_WITHIN, Heard, Machine, Sources, measure};

// What an armed node does by its look.
mod acts;
// And the file that arms it.
mod armed;
// And what it believes of machines' words and its own links file.
mod believes;
mod borne;
mod listed_by;
// And how it cordons a machine before it empties it.
mod cordons;
// And how it has a machine it started dialled at once.
mod dials;
// And which node a machine takes as the one that empties it.
mod emptied_by;
// And how it empties a machine before it stops it.
mod empties;
// And how it asks another landing in the same emptying.
mod empties_again;
// And how it fills a machine it started.
mod fills;
// And which machines it fills beside those it may stop.
mod fills_too;
// And which machines another stopped it keeps to start.
mod left;
// And what its look says holds the start of one of those.
mod left_unstarted;
// And how it starts a stopped machine that bears a mark root names.
mod marked;
// And how it starts one between its looks, the second need rises.
mod needs;
// And which machines its look reads past.
mod passes;
// And what its machine's record says of its arming.
mod says_armed;
// And how it asks for its machine's stop once its keeper releases it.
mod released;
// And how it starts a machine it stopped.
mod starts;
// And how it asks for its own machine to be stopped.
mod stops_itself;
// And how long a start or a stop it asked took.
mod timed;
// And why it starts no machine that reads stopped.
mod unstarted;
// And why it stops no machine at a look.
mod whys;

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
    let mut machine = saying(name, looked.map(|minute| json!({"looked": at(minute)})));
    machine.heard = Heard::ThisRun;
    machine
}

/// The machine `name` as a store holds it, no link having spoken of
/// it this run, its node saying `word` of stopping and starting
/// machines as its record says it, or no such word.
fn saying(name: &str, word: Option<serde_json::Value>) -> Machine {
    let mut record = serde_json::to_value(measure(name, &Sources::nowhere())).expect("a record");
    if let Some(word) = word {
        record["stops_and_starts"] = word;
    }
    serde_json::from_value(record).expect("a machine")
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

// A node that hears no other is the one to act, and its line says
// whose it is and the word it looked by, so no reader takes a dry
// line for an act or one node's line for another's.
#[test]
fn a_node_alone_is_the_one_to_act_and_its_line_says_it_asked_nothing() {
    let alone = vec![vec![machine("skiff", Some(0))]; 4];
    let found = looked(&alone, Instant::now());
    let (line, said) = &found[3];
    assert_eq!(
        serde_json::to_value(line).expect("a line"),
        json!({"at": at(3), "machine": "skiff", "word": "dry", "acts": true}),
        "the line of a node alone"
    );
    assert_eq!(*said, None, "it stood back from nothing");
}

// A node just started has met no machine a link hasn't spoken of
// yet, so it would judge itself alone at every restart: until it
// has looked for as long as a word may stand before it is taken as
// silent it is the one to act on nothing, and its line says that it
// listens still, which is no standing back.
#[test]
fn a_node_just_begun_listens_before_it_is_the_one_to_act() {
    let alone = vec![vec![machine("skiff", Some(0))]; 4];
    let found = looked(&alone, Instant::now());
    for (line, said) in &found[..3] {
        assert!(
            !line.acts && line.listening && said.is_none(),
            "a node inside its first three minutes: {line:?}, {said:?}"
        );
    }
    assert_eq!(
        serde_json::to_value(&found[0].0).expect("a line"),
        json!({
            "at": at(0), "machine": "skiff", "word": "dry", "acts": false, "listening": true
        }),
        "the line of a node just begun"
    );
    let (line, _) = &found[3];
    assert!(line.acts && !line.listening, "three minutes on: {line:?}");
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
        json!({
            "at": at(11), "machine": "skiff", "word": "dry", "acts": false, "yields_to": "heron"
        }),
        "the line of a node that isn't the one, naming heron, before it by name"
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
    let found = looked(&looks, Instant::now());
    for (line, said) in &found {
        assert!(
            line.unknown.is_empty() && line.yields_to.is_none() && said.is_none(),
            "a record unheard is judged: {line:?}, {said:?}"
        );
    }
    assert!(found[3].0.acts, "a record unheard keeps it from acting");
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
    let found = looked(&vec![named; 4], Instant::now());
    let (line, said) = &found[3];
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
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).expect("its mode");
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

// A word is taken past no link and only from a folder held to what
// its file is: a link to a word that would be taken, a folder its
// group may write, where anyone of the group could lay or swap the
// file, and a link where the folder goes are each a word not taken.
#[test]
fn a_word_is_taken_past_no_link_and_from_no_folder_others_may_write() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = dir.path().join("stops-and-starts");
    fs::create_dir(&folder).expect("the folder");
    let mode = |path: &Path, mode| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("its mode");
    };
    mode(&folder, 0o700);
    let elsewhere = dir.path().join("a-word");
    fs::write(&elsewhere, DRY).expect("a word that would be taken");
    mode(&elsewhere, 0o600);
    let file = folder.join(WORD_FILE);
    std::os::unix::fs::symlink(&elsewhere, &file).expect("a link where the word goes");
    assert!(
        matches!(word(&folder), Word::Untaken(_)),
        "a word read through a link: {:?}",
        word(&folder)
    );
    fs::remove_file(&file).expect("the link taken away");
    fs::rename(&elsewhere, &file).expect("the word laid");
    assert_eq!(word(&folder), Word::Dry, "the word in its own folder");
    mode(&folder, 0o770);
    assert!(
        matches!(word(&folder), Word::Untaken(why) if why.contains("may write its folder")),
        "a word in a folder its group may write"
    );
    mode(&folder, 0o700);
    let linked = dir.path().join("linked");
    std::os::unix::fs::symlink(&folder, &linked).expect("a link where the folder goes");
    assert!(
        matches!(word(&linked), Word::Untaken(_)),
        "a word in a folder a link stands for: {:?}",
        word(&linked)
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
        listening: false,
        yields_to: None,
        to_empty: ToEmpty::default(),
        unknown: Vec::new(),
        unknown_more: 0,
        would: None,
        turned: false,
        stays: Vec::new(),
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
    fs::write(&elsewhere, "another's\n").expect("a file elsewhere");
    std::os::unix::fs::symlink(&elsewhere, &file).expect("a link in its place");
    assert!(keep(dir.path(), &line(4)).is_err(), "a link is kept to");
    assert_eq!(
        fs::read_to_string(&elsewhere).expect("the file elsewhere"),
        "another's\n",
        "a line is written through a link"
    );
    assert!(
        keep(&dir.path().join("gone"), &line(5)).is_err(),
        "a folder nobody laid is made by a line"
    );
}

// A link where the day's file goes may lead nowhere: a line is kept
// through no such link either, the refusal is that of a name with a
// link at its end, and nothing is made where the link leads or
// beside it.
#[test]
fn a_line_is_kept_through_no_link_that_leads_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let found = looked(&[vec![machine("skiff", Some(0))]], Instant::now());
    let [(line, _)] = found.as_slice() else {
        panic!("wanted the one line of one look: {found:?}");
    };
    let elsewhere = dir.path().join("elsewhere");
    let file = dir.path().join("2026-12-15.jsonl");
    std::os::unix::fs::symlink(&elsewhere, &file).expect("a link that leads nowhere");
    let refused = keep(dir.path(), line).expect_err("a line kept through a link");
    assert_eq!(
        refused.raw_os_error(),
        Some(rustix::io::Errno::LOOP.raw_os_error()),
        "wanted the refusal of a name that ends in a link: {refused}"
    );
    let held = fs::symlink_metadata(&elsewhere).map(|held| held.len());
    assert_eq!(
        held.map_err(|none| none.kind()),
        Err(io::ErrorKind::NotFound),
        "wanted nothing made where the link leads"
    );
    let mut stands: Vec<_> = (fs::read_dir(dir.path()).expect("the folder read"))
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    stands.sort();
    assert_eq!(
        stands,
        ["2026-12-15.jsonl"],
        "wanted the link alone left in the folder"
    );
    assert!(
        fs::symlink_metadata(&file).is_ok_and(|link| link.is_symlink()),
        "wanted the link left a link"
    );
}

// The word laid, taken away, laid by another and laid again: the
// node's log is told once at each change and never at a look
// between; its machine's record says when it looked only while it
// looks; and what it held begins anew once the word has gone.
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

// A word that can't be read at a look costs that look and nothing
// the node held: its log is told once that it missed a look and
// why, its record says the last look it made, and its log is told
// once more as the word is read again, so one line that it missed a
// look never stands for good.
#[test]
fn a_look_missed_costs_nothing_it_held_and_its_log_is_told_as_it_looks_again() {
    let folder = Path::new("/state/stops-and-starts");
    let mut looped = Looped::default();
    let said = |looped: &Looped| looped.slot.said().map(|said| said.looked);
    let both = [machine("skiff", Some(0)), machine("tern", Some(0))];
    let first = Instant::now();
    let (looking, _) = looped.take(folder, Word::Dry, when(1));
    let looking = looking.expect("it looks");
    looking.look("skiff", &both, read(None, 1), first);
    looped.take(folder, Word::Dry, when(2));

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
        looped.take(folder, Word::Dry, when(5)).1.as_deref(),
        Some(
            "looks again at what it would stop or start: the word in /state/stops-and-starts \
             is read again"
        ),
        "a word read again after a read that failed"
    );
    let (looking, again) = looped.take(folder, Word::Dry, when(6));
    assert_eq!(again, None, "a line at the look after");
    let looking = looking.expect("it looks on");
    let (line, _) = looking.look("skiff", &both, read(None, 6), first + HEARD_WITHIN * 2);
    assert!(
        line.unknown.is_empty() && !line.listening,
        "what it held is begun anew by a look missed: {line:?}"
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

// A node's own record is one no link speaks of, and it is by that
// record that a node reads whether it is armed itself: so its look
// takes its own in beside those a link spoke of, and an armed node
// stands down to none that only looks.
#[test]
fn an_armed_nodes_look_reads_its_own_record_and_stands_down_to_none_that_only_looks() {
    let both = |minute: u64| {
        let mut heron = saying("heron", Some(json!({"looked": at(minute), "armed": false})));
        heron.heard = Heard::ThisRun;
        let skiff = saying("skiff", Some(json!({"looked": at(minute), "armed": true})));
        vec![heron, skiff]
    };
    let looks: Vec<Vec<Machine>> = (0..4).map(both).collect();

    let found = looked(&looks, Instant::now());

    let (line, _) = &found[3];
    assert_eq!(
        (line.acts, line.yields_to.as_deref()),
        (true, None),
        "wanted skiff, armed by its own record, to act beside heron, which only looks: {line:?}"
    );
}
