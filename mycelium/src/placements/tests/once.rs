//! Cases of a machine's facts said once in a day's file, and of the
//! placements read back from the lines that name them.

use std::fs;
use std::path::Path;

use super::named::{realm, weighed};
use crate::placement::tests::needing;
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
