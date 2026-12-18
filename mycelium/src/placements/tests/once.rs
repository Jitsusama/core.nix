//! Cases of a machine's facts said once in a day's file, and of the
//! placements read back from the lines that name them.

use std::fs;
use std::path::Path;

use super::named::{realm, weighed};
use crate::placement::tests::{machine, needing};
use crate::placements::{Log, Record};

/// The day every placement here is kept under.
const DAY: jiff::civil::Date = jiff::civil::date(2026, 10, 29);

/// A placement of work that names no machine among skiff, tern and
/// wren, each as [`realm`] makes it, so two made here are the same
/// placement.
fn open() -> Record {
    weighed(needing(Vec::new()), false, realm())
}

/// [`open`], made after tern measured itself again and found less of
/// its disk free.
fn after_tern_moved() -> Record {
    let mut later = open();
    "2026-10-29T06:05:00Z".clone_into(&mut later.machines[1].measured_at);
    later.machines[1].disk_free = Some(7);
    later
}

/// What `folder` keeps of [`DAY`], as text.
fn kept_of_the_day(folder: &Path) -> String {
    fs::read_to_string(folder.join(format!("{DAY}.jsonl"))).expect("the day's file")
}

/// How many lines of `text` say a machine's facts.
fn facts_said(text: &str) -> usize {
    let opens = |line: &&str| line.starts_with(r#"{"hash":"#);
    text.lines().filter(opens).count()
}

/// The hash `line` says its facts under.
fn hash_said(line: &str) -> String {
    let said = serde_json::from_str::<serde_json::Value>(line).expect("a line of facts reads");
    said["hash"]
        .as_str()
        .expect("facts say their hash")
        .to_owned()
}

/// The placements `folder` keeps, in the order of their days, and what
/// reading says of each file whose lines it passed over: no line is
/// passed over here, each being read as a placement whole.
fn read_saying(folder: &Path) -> (Vec<Record>, Vec<String>) {
    let mut files: Vec<_> = fs::read_dir(folder)
        .expect("the folder lists")
        .map(|entry| entry.expect("an entry").path())
        .filter(|file| file.extension().is_some_and(|kind| kind == "jsonl"))
        .collect();
    files.sort();
    let records = files
        .iter()
        .flat_map(|file| {
            let text = fs::read_to_string(file).expect("a day's file");
            let read = |line: &str| serde_json::from_str(line).expect("a line is a placement");
            text.lines().map(read).collect::<Vec<Record>>()
        })
        .collect();
    (records, Vec::new())
}

/// The placements `folder` keeps, where reading passed no line over.
fn read_whole(folder: &Path) -> Vec<Record> {
    let (records, said) = read_saying(folder);
    assert!(
        said.is_empty(),
        "every line finds the facts it names in its own file: {said:?}"
    );
    records
}

#[test]
fn machines_placed_among_twice_in_a_day_are_said_whole_once() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let log = Log::at(folder.path().to_owned());
    log.keep_each(&open(), DAY).expect("the first is kept");
    log.keep_each(&open(), DAY).expect("the second is kept");
    let kept = kept_of_the_day(folder.path());
    assert_eq!(
        kept.matches(r#""measured_at""#).count(),
        3,
        "each of the three machines says when it measured itself once in the day's file, \
         though two placements were made among them"
    );
}

#[test]
fn facts_a_thousand_lines_have_named_are_said_anew_for_the_next() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let log = Log::at(folder.path().to_owned());
    let placed = open();
    for _ in 0..1000 {
        log.keep_each(&placed, DAY).expect("each is kept");
    }
    let kept = kept_of_the_day(folder.path());
    assert_eq!(
        kept.matches(r#""measured_at""#).count(),
        3,
        "a thousand placements among three machines that stand as they were say each \
         machine's facts once"
    );
    log.keep_each(&placed, DAY).expect("one more is kept");
    let kept = kept_of_the_day(folder.path());
    assert_eq!(
        kept.matches(r#""measured_at""#).count(),
        6,
        "the placement after a thousand says each machine's facts anew, so a line of \
         facts lost costs a machine no more than a thousand placements"
    );
}

#[test]
fn a_placement_made_after_a_figure_moved_reads_back_as_made_over_the_facts_said_before() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let log = Log::at(folder.path().to_owned());
    log.keep_each(&open(), DAY).expect("the first is kept");
    log.keep_each(&after_tern_moved(), DAY)
        .expect("the second is kept");
    assert_eq!(
        facts_said(&kept_of_the_day(folder.path())),
        3,
        "tern's facts are said once, and what moved in them in the second placement's line"
    );
    assert_eq!(
        read_whole(folder.path()),
        [open(), after_tern_moved()],
        "each placement reads back with the facts placing read as it was made"
    );
}

#[test]
fn a_figure_a_machine_no_longer_says_is_said_gone_in_what_moved() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let log = Log::at(folder.path().to_owned());
    let mut unmeasured = open();
    unmeasured.machines[1].disk_free = None;
    log.keep_each(&open(), DAY).expect("the first is kept");
    log.keep_each(&unmeasured, DAY).expect("the second is kept");
    assert_eq!(
        facts_said(&kept_of_the_day(folder.path())),
        3,
        "tern's facts are said once, and the second placement's line says its free disk gone"
    );
    assert_eq!(
        read_whole(folder.path()),
        [open(), unmeasured],
        "each placement reads back with the facts placing read as it was made"
    );
}

#[test]
fn facts_that_moved_by_more_than_a_line_says_are_said_anew() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let log = Log::at(folder.path().to_owned());
    let mut relinked = open();
    relinked.machines[1].links = (0..64)
        .map(|link| format!("a-machine-linked-to-{link:04}"))
        .collect();
    log.keep_each(&open(), DAY).expect("the first is kept");
    log.keep_each(&relinked, DAY).expect("the second is kept");
    assert_eq!(
        facts_said(&kept_of_the_day(folder.path())),
        4,
        "tern's facts are said a second time once over a kilobyte of them moved"
    );
    assert_eq!(
        read_whole(folder.path()),
        [open(), relinked],
        "each placement reads back with the facts placing read as it was made"
    );
}

// A merge patch says a member gone by saying it null, so it can't say
// a member that is null inside what a machine newly says.
#[test]
fn facts_that_what_moved_can_not_say_are_said_anew() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let log = Log::at(folder.path().to_owned());
    let mut updated = open();
    updated.machines[1].updated = Some(serde_json::json!({"commit": "b2c3", "restart": null}));
    log.keep_each(&open(), DAY).expect("the first is kept");
    log.keep_each(&updated, DAY).expect("the second is kept");
    assert_eq!(
        facts_said(&kept_of_the_day(folder.path())),
        4,
        "tern's facts are said a second time, since what moved laid over the first \
         would not read back as the machine placing read"
    );
    assert_eq!(
        read_whole(folder.path()),
        [open(), updated],
        "each placement reads back with the facts placing read as it was made"
    );
}

#[test]
fn a_line_that_names_facts_its_file_no_longer_says_is_passed_over() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let log = Log::at(folder.path().to_owned());
    let mut of_skiff = open();
    of_skiff.machines.truncate(1);
    log.keep_each(&of_skiff, DAY).expect("the first is kept");
    log.keep_each(&open(), DAY).expect("the second is kept");
    let kept = kept_of_the_day(folder.path());
    let lines: Vec<&str> = kept.lines().collect();
    assert_eq!(
        lines.len(),
        5,
        "skiff's facts, the first placement, tern's and wren's facts, the second"
    );
    let without_tern = [lines[0], lines[1], lines[3], lines[4]].join("\n");
    let file = folder.path().join(format!("{DAY}.jsonl"));
    fs::write(&file, without_tern).expect("rewritten");
    let terns = hash_said(lines[2]);
    let (kept, said) = read_saying(folder.path());
    assert_eq!(
        kept,
        [of_skiff],
        "the placement whose machines are all said reads, and the one that names \
         facts cut from the file is passed over, not read with a machine short"
    );
    assert_eq!(
        said,
        [format!(
            "{}: lines passed over, each naming facts of a machine the file doesn't say: \
             1 ({terns})",
            file.display()
        )],
        "the file is said to hold one line passed over, which named tern's facts"
    );
}

#[test]
fn what_a_file_lacks_is_said_in_one_line_that_names_four_of_the_facts_at_most() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let log = Log::at(folder.path().to_owned());
    let mut six = realm();
    six.extend([
        machine("heron", "linux", 16, &[]),
        machine("kestrel", "linux", 24, &[]),
        machine("osprey", "linux", 64, &[]),
    ]);
    let among_six = weighed(needing(Vec::new()), false, six);
    log.keep_each(&among_six, DAY)
        .expect("the placement is kept");
    let kept = kept_of_the_day(folder.path());
    let lines: Vec<&str> = kept.lines().collect();
    assert_eq!(
        lines.len(),
        7,
        "each of the six machines' facts, then the placement among them"
    );
    let mut hashes: Vec<String> = lines[..6].iter().map(|line| hash_said(line)).collect();
    hashes.sort();
    let file = folder.path().join(format!("{DAY}.jsonl"));
    fs::write(&file, [lines[6]; 7].join("\n")).expect("rewritten");
    let (kept, said) = read_saying(folder.path());
    assert!(
        kept.is_empty(),
        "no line reads once the file says none of the facts it names: {kept:?}"
    );
    assert_eq!(
        said,
        [format!(
            "{}: lines passed over, each naming facts of a machine the file doesn't say: \
             7 ({}, {}, {}, {} and 2 more)",
            file.display(),
            hashes[0],
            hashes[1],
            hashes[2],
            hashes[3]
        )],
        "seven lines that named six machines' facts are said with four of the hashes \
         and how many more there are"
    );
}

#[test]
fn a_line_kept_whole_by_a_node_from_before_reads_as_it_was_made() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let whole = serde_json::to_string(&open()).expect("a record says itself whole");
    fs::write(folder.path().join(format!("{DAY}.jsonl")), whole + "\n").expect("written");
    assert_eq!(
        read_whole(folder.path()),
        [open()],
        "a line that says each machine's facts whole reads as the placement it kept"
    );
}

#[test]
fn the_next_days_file_says_each_machine_again_and_reads_alone() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let log = Log::at(folder.path().to_owned());
    let next = DAY.tomorrow().expect("a day after");
    log.keep_each(&open(), DAY).expect("the first is kept");
    log.keep_each(&after_tern_moved(), next)
        .expect("the second is kept");
    fs::remove_file(folder.path().join(format!("{DAY}.jsonl"))).expect("the first day is let go");
    assert_eq!(
        read_whole(folder.path()),
        [after_tern_moved()],
        "a day's placements read from its own file once the day before is let go"
    );
}
