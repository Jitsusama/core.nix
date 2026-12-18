//! Whether a count says it met all it was asked of, and which part of
//! the machine's disk a class says it is: what a reader that knows no
//! path of the machine's sums the kept counts by, and how it tells a
//! count that holds less than the disk does from one that holds it all.

use super::walked::{Made, WHO, classes};
use disk_guard::accounting::{Counted, KEPT, keep, kept};
use disk_guard::walked::{MOST, Most, count};
use serde_json::Value;

/// A folder of two files, and one beside it of one.
fn made() -> Made {
    let mut made = Made::default();
    made.folder("/w", 1)
        .file("/w/a", 10)
        .file("/w/b", 5)
        .folder("/v", 1)
        .file("/v/c", 7);
    made
}

#[test]
fn a_walk_is_whole_only_where_it_read_all_it_was_asked_of() {
    let declared = classes(&[("v", &["/v"], false), ("w", &["/w"], false)]);
    let walked = count(&made(), &declared, &[], 1, WHO, &|| false).unwrap();
    assert!(
        walked.whole && walked.notes.len() == 1,
        "a walk that read every root and all beneath each isn't said whole: {:?}",
        walked.notes
    );
    // A root that never was holds nothing, and nothing of it is lost.
    let absent = classes(&[("gone", &["/gone"], false), ("w", &["/w"], false)]);
    let walked = count(&made(), &absent, &[], 1, WHO, &|| false).unwrap();
    assert!(
        walked.whole && walked.notes.len() == 1,
        "a root that isn't there left the walk short, or was said gone: {:?}",
        walked.notes
    );
    // A folder gone since its root was listed holds nothing, whether
    // its opening or its listing says so: on a machine whose count
    // rests for hours, folders listed before a rest are gone after it.
    let mut left = made();
    left.refusing("/w/left", libc::ENOENT)
        .unlisted("/w/emptied", libc::ENOENT);
    let walked = count(&left, &declared, &[], 1, WHO, &|| false).unwrap();
    assert!(
        walked.whole,
        "a folder gone since it was listed left the walk short: {:?}",
        walked.notes
    );
    // One moved meanwhile may lie where the walk had been, so how many
    // were gone is said, with the first.
    let gone = |note: &String| {
        note.starts_with("2 of the folders beneath the roots were gone when")
            && note.contains("the first /w/emptied:")
    };
    assert!(
        walked.notes.iter().any(gone) && walked.notes.len() == 2,
        "two folders gone since they were listed weren't said so: {:?}",
        walked.notes
    );
    // Another process named the folder, so a name that breaks a line
    // is said quoted, on the note's one line.
    let mut broken = made();
    broken.refusing("/w/le\nft", libc::ENOENT);
    let walked = count(&broken, &declared, &[], 1, WHO, &|| false).unwrap();
    let quoted = |note: &String| note.contains(r#"the first "/w/le\nft":"#);
    assert!(
        walked.notes.iter().any(quoted),
        "a gone folder's name was said as it is: {:?}",
        walked.notes
    );
    // A folder beneath a root that won't list.
    let mut shut = made();
    shut.unlisted("/w/shut", libc::EACCES);
    let walked = count(&shut, &declared, &[], 1, WHO, &|| false).unwrap();
    assert!(
        !walked.whole && walked.notes.len() > 1,
        "a walk that couldn't list a folder beneath a root is said whole: {:?}",
        walked.notes
    );
    // A root that won't list.
    let mut mute = made();
    mute.unlisted("/mute", libc::EIO);
    let with_mute = classes(&[("mute", &["/mute"], false), ("w", &["/w"], false)]);
    let walked = count(&mute, &with_mute, &[], 1, WHO, &|| false).unwrap();
    assert!(
        !walked.whole && walked.notes.len() > 1,
        "a walk that couldn't read a root is said whole: {:?}",
        walked.notes
    );
    // Room in mind for one thing, and a file of two names met after a
    // folder: what the second name holds is laid to no class.
    let mut full = made();
    full.folder("/w/in", 1)
        .name_of("/w/one", 30, 9)
        .name_of("/w/two", 30, 9);
    let most = Most { minded: 1, ..MOST };
    let walked = count(full.keeping(most), &declared, &[], 1, WHO, &|| false).unwrap();
    assert!(
        !walked.whole && walked.notes.len() > 1,
        "a walk that came to the most it keeps in mind is said whole: {:?}",
        walked.notes
    );
}

#[test]
fn a_walk_s_classes_say_the_part_their_machine_declared() {
    let mut declared = classes(&[("v", &["/v"], false), ("w", &["/w"], false)]);
    declared.get_mut("w").unwrap().part = "trees".to_owned();
    let walked = count(&made(), &declared, &[], 1, WHO, &|| false).unwrap();
    let parts: Vec<(&str, &str)> = (walked.classes.iter())
        .map(|class| (class.name.as_str(), class.part.as_str()))
        .collect();
    assert_eq!(
        parts,
        [("v", ""), ("w", "trees")],
        "each class with the part it declared, and none where it declared none"
    );
}

/// The one count kept in the state folder `state`, as its file holds it.
fn written(state: &std::path::Path) -> Value {
    let text = std::fs::read_to_string(state.join(KEPT)).unwrap();
    let all: Value = serde_json::from_str(&text).unwrap();
    all[0].clone()
}

#[test]
fn a_kept_count_writes_a_part_where_one_is_declared_and_whole_only_where_it_isnt() {
    let state = tempfile::tempdir().unwrap();
    let mut counted: Counted = super::accounting::counted(7, 1_797_500_000.0);
    counted.classes.push(super::accounting::trees(1));
    counted.classes[1].part = "trees".to_owned();
    keep(state.path(), counted.clone()).unwrap();
    let said = written(state.path());
    assert_eq!(
        (
            said.get("whole"),
            said["classes"][0].get("part"),
            said["classes"][1]["part"].as_str()
        ),
        (None, None, Some("trees")),
        "a whole count says nothing of it, and a class says its part only where its \
         machine declared one: {said}"
    );
    assert_eq!(
        kept(state.path()),
        [counted.clone()],
        "a count written without the word doesn't read back as whole"
    );
    counted.whole = false;
    keep(state.path(), counted.clone()).unwrap();
    let said = written(state.path());
    assert_eq!(
        said.get("whole"),
        Some(&Value::Bool(false)),
        "a count that isn't whole doesn't say so in what is kept: {said}"
    );
    assert_eq!(
        kept(state.path()),
        [counted],
        "a count kept as not whole reads back as whole"
    );
}
