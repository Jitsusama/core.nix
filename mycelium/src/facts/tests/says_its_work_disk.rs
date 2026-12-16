//! The tests of what a machine says of its work disk: the disk of
//! the data home its node looks in for a queue's record another
//! account keeps, where that is another disk than its home's, and
//! how such a word is read when another node says it.

use std::io::{ErrorKind, Write as _, stderr};
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::super::{Sources, measure};
use super::says_what_it_was_built_from::{heard_from_text, held_first, said_with};

// What holds a read until its case frees it, and gives it up; the
// cases of a harness's link beside hold their reading by it too.
pub(super) mod gives_up;
// How long a measure's sources say it waits for its work disk.
mod as_sources_say;
// How long a measure waits for its work disk.
mod in_time;
// How often the log is told that a disk's read wasn't done in time.
mod paced;
// What measures made at once cost one another: nothing.
mod side_by_side;
mod under_a_second;

/// What tells the log of a work disk said in a way that isn't read.
const WHAT: &str = "a machine's work disk";

/// How far what a machine says is free of a disk may lie from what
/// the test reads of that disk a moment later, in bytes: other tests
/// write on it between the two.
const WRITTEN_BETWEEN: u64 = 256 << 20;

/// A folder the system numbers another disk than the one `beside`
/// is on: the kernel's own on Linux, and its devices' on a Mac. A
/// build may lay `/dev` on the disk it builds on, so it is asked of
/// each, never taken as so.
fn apart_from(beside: &Path) -> &'static Path {
    let numbered = |folder: &Path| folder.metadata().map(|read| read.dev()).ok();
    let here = numbered(beside).expect("the disk the test's folder is on");
    let apart = |folder: &&Path| numbered(folder).is_some_and(|there| there != here);
    (["/proc", "/dev"].map(Path::new).into_iter())
        .find(apart)
        .expect("a folder on another disk than the test's own")
}

/// Where a node whose data home is `data_home` looks for the record.
fn record_in(data_home: &Path) -> PathBuf {
    data_home.join("mycelium").join("queue.json")
}

/// What a machine read from `sources` says under `work_disk`: none
/// where its record holds no such key.
fn said_by(sources: &Sources) -> Option<Value> {
    let machine = serde_json::to_value(measure("tern", sources)).expect("a record");
    machine.get("work_disk").cloned()
}

/// What a machine says under `work_disk` whose account's home is
/// `home` and whose node looks for the record at `record`.
fn says(home: &Path, record: Option<&Path>) -> Option<Value> {
    said_by(&Sources {
        home: home.to_owned(),
        found_queue: record.map(Path::to_owned),
        ..Sources::nowhere()
    })
}

/// The size of the disk `folder` is on and what its account may
/// write of it, in bytes, as the system says them.
fn disk_of(folder: &Path) -> (u64, u64) {
    let disk = rustix::fs::statvfs(folder).expect("the disk it is on");
    (disk.f_blocks * disk.f_frsize, disk.f_bavail * disk.f_frsize)
}

/// Whether a pipe lies at `name`, laid by the system's `mkfifo`:
/// the library that reads a disk here lays none on a Mac. Where no
/// such program is on the path the case says aloud, past what a
/// test's run holds back, that it judged nothing of a pipe.
fn pipe_laid(name: &Path) -> bool {
    match std::process::Command::new("mkfifo").arg(name).status() {
        Err(none) if none.kind() == ErrorKind::NotFound => {
            let aloud = "a_data_home_is_read_where_a_link_leads_and_nothing_above_it_is judged \
                         nothing: of a pipe at its name, no `mkfifo` on the path\n";
            stderr().write_all(aloud.as_bytes()).expect("said aloud");
            false
        }
        made => {
            let made = made.expect("mkfifo runs");
            assert!(made.success(), "a pipe is laid at {}", name.display());
            true
        }
    }
}

/// The size `said`, a machine's word of its work disk, gives it.
fn size_said(said: Option<Value>) -> Option<Value> {
    said.map(|disk| disk["size"].clone())
}

// A machine whose node looks for the record in a data home on
// another disk than its home's says that disk under one key, its
// size and what its account may write of it, whether the folder the
// record lies in is made yet or not, and whether its node is told
// of a record elsewhere or not. One disk holding both, no record
// looked for and a home that can't be read each say nothing of it,
// the key absent.
#[test]
fn a_machine_says_the_disk_its_node_shares_where_it_is_another_than_its_homes() {
    let shared = tempfile::tempdir().expect("a folder");
    let record = record_in(shared.path());
    let apart = apart_from(shared.path());

    let said = says(apart, Some(&record)).expect("a disk apart from its home's is said");
    let (size, free) = disk_of(shared.path());
    let said_free = said["free"].as_u64().expect("what is free, as a count");
    assert_eq!(
        said,
        json!({"size": size, "free": said_free}),
        "the size of the disk its data home is on, and nothing but the two"
    );
    assert!(
        said_free.abs_diff(free) <= WRITTEN_BETWEEN,
        "what its account may write of that disk: {said_free} said, {free} read"
    );
    std::fs::create_dir(record.parent().expect("its folder")).expect("the folder made");
    std::fs::write(&record, "{}").expect("a record in it");
    assert_eq!(
        size_said(says(apart, Some(&record))),
        Some(json!(size)),
        "the same disk once the folder is made and a record lies in it"
    );
    let told = Sources {
        home: apart.to_owned(),
        told_queue: Some(apart.join("queue.json")),
        found_queue: Some(record.clone()),
        ..Sources::nowhere()
    };
    assert_eq!(
        size_said(said_by(&told)),
        Some(json!(size)),
        "and where its node is told of a record elsewhere, which it then reads"
    );

    let home = shared.path().join("home");
    std::fs::create_dir(&home).expect("its home");
    assert_eq!(
        says(&home, Some(&record)),
        None,
        "one disk holds both: no key, never null or a disk of no size"
    );
    assert_eq!(says(apart, None), None, "no record is looked for");
    assert_eq!(
        says(&apart.join("no-home-here"), Some(&record)),
        None,
        "its home can't be read, so no disk is told apart from it"
    );
}

// The data home is read wherever a link at its name, or at its
// home's, leads, and nothing above it is: one that doesn't stand
// says nothing, as while a disk mounted above it isn't mounted. A
// pipe laid at its name is no folder and holds nobody, and what the
// system gives no size is no disk to say.
#[test]
fn a_data_home_is_read_where_a_link_leads_and_nothing_above_it_is() {
    let shared = tempfile::tempdir().expect("a folder");
    let apart = apart_from(shared.path());
    let size = Some(json!(disk_of(shared.path()).0));

    let (real, linked) = (shared.path().join("real"), shared.path().join("linked"));
    std::fs::create_dir(&real).expect("a data home");
    symlink(&real, &linked).expect("a link to it");
    assert_eq!(
        size_said(says(apart, Some(&record_in(&linked)))),
        size,
        "a data home that is a link is read where it leads"
    );
    let away = shared.path().join("away");
    symlink(apart, &away).expect("a link to the folder apart");
    assert_eq!(
        size_said(says(&away, Some(&record_in(&real)))),
        size,
        "and so is a home that is a link: its disk is the one it leads to"
    );

    let unmade = record_in(&shared.path().join("unmade"));
    assert_eq!(
        says(apart, Some(&unmade)),
        None,
        "a data home that doesn't stand: never the folder above it"
    );
    let pipe = shared.path().join("pipe");
    if pipe_laid(&pipe) {
        assert_eq!(
            says(apart, Some(&record_in(&pipe))),
            None,
            "a pipe at its name is no data home"
        );
        assert_eq!(
            crate::lines::said_holding("work disk"),
            [""; 0],
            "and the read of it comes back at once, never as one not done in time"
        );
    }
    // The kernel's own folder holds no file and is given no size on
    // Linux; a Mac has none, and says nothing for want of it.
    assert_eq!(
        says(shared.path(), Some(&record_in(Path::new("/proc")))),
        None,
        "what is given no size is no disk to fill"
    );
}

// A record keeps a work disk another node said, a size and what is
// free as counts, through a plain read and through each reader that
// holds the record whole first; a key more within it is read past, a
// disk with all of it free is one, and the log is told nothing.
#[test]
fn a_record_keeps_the_work_disk_another_node_said() {
    let whole = json!({"size": 984, "free": 172});
    let word = r#"{"size":984,"free":172,"more":[1]}"#;
    assert_eq!(heard_from_text("work_disk", word), whole, "from text");
    for (reader, read) in held_first(&said_with("work_disk", word)) {
        let machine = read.unwrap_or_else(|why| panic!("under {reader}: {why}"));
        assert_eq!(
            serde_json::to_value(machine).expect("a record")["work_disk"],
            whole,
            "under {reader}"
        );
    }
    let empty = json!({"size": 984, "free": 984});
    assert_eq!(
        heard_from_text("work_disk", &empty.to_string()),
        empty,
        "a disk with all of it free"
    );
    assert_eq!(
        crate::lines::said_holding(WHAT),
        [""; 0],
        "and the log is told nothing of a word it reads"
    );
}

// A word that says no size and no free space as counts, or says
// them of no disk to fill, is no work disk, and so is one that can't
// be read at all: none said, the record kept, and the log told once
// of it, however often it is heard. Each is heard on a thread of
// its own, as a node that hears no other such word would.
#[test]
fn a_work_disk_said_in_another_shape_is_none_said_and_the_log_is_told_once() {
    for (word, shown) in [
        ("7", "a number"),
        (r#"{"size":984}"#, "a map"),
        (r#"{"size":"984","free":172}"#, "a map"),
        (r#"{"size":984,"free":-1}"#, "a map"),
        (r#"{"size":0,"free":0}"#, "a map"),
        (r#"{"size":984,"free":985}"#, "a map"),
        ("[984,172]", "a list"),
        (r#""full""#, "text"),
        ("null", "null or past reading"),
        ("1e999", "null or past reading"),
    ] {
        let heard = || {
            let kept = ["first", "again"].map(|_| heard_from_text("work_disk", word));
            (kept, crate::lines::said_holding(WHAT))
        };
        let (kept, told) = std::thread::scope(|scope| scope.spawn(heard).join())
            .unwrap_or_else(|_| panic!("{word} costs more than itself"));
        assert_eq!(kept, [Value::Null, Value::Null], "{word} from text, twice");
        assert_eq!(
            told,
            [format!(
                "{WHAT} was said as {shown}, which this build doesn't know and reads as \
                 none said"
            )],
            "{word}: one line, heard twice"
        );
    }
}
