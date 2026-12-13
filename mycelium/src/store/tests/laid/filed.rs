//! A message filed straight into its day's folder: where it lies, and
//! that every store answers a filing as it answers a put.

use super::*;
use crate::store::memory::Memory;

/// Three hours, in milliseconds.
const HOURS: i64 = 3 * 60 * 60 * 1000;

/// A store over folders of its account's alone, which nothing
/// closes, and its messages' folder.
fn alone() -> (tempfile::TempDir, Folders, PathBuf) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
    let messages = mesh.join("messages");
    for own in [&mesh.join("presence"), &messages, &claims] {
        fs::create_dir_all(own).expect("the folder");
    }
    for own in [&mesh, &mesh.join("presence"), &messages, &claims] {
        fs::set_permissions(own, fs::Permissions::from_mode(0o755)).expect("its own");
    }
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    (dir, store, messages)
}

/// What `said` is as a file of `folder` reads it, if one stands there
/// for the message `id`.
fn lies_in(folder: &Path, id: &str) -> Option<Value> {
    let held = fs::read(folder.join(format!("{id}.json"))).ok()?;
    serde_json::from_slice(&held).ok()
}

/// What `store` answers as two lines sent hours ago are filed and put
/// by turns, the first filed first and the second put first, with
/// whether the first then reads as it was said and both are listed,
/// and the first's id.
fn filed_and_put(store: &impl Store) -> (Vec<bool>, String) {
    let filed = sent_by("OSPREY01", HOURS, "h1");
    let put = sent_by("OSPREY01", HOURS, "h2");
    let said = |id: &str| says(id, "OSPREY01", "said hours ago");
    // A session it says of itself is left out, as a put leaves it.
    let mut with_session = said(&filed);
    with_session["session"] = json!("s-osprey");
    let mut answers = vec![
        store.file_message(&filed, &with_session).expect("filed"),
        store.file_message(&filed, &said(&filed)).expect("again"),
        store.put_message(&filed, &said(&filed)).expect("put"),
        store.put_message(&put, &said(&put)).expect("put first"),
        store.file_message(&put, &said(&put)).expect("filed"),
    ];
    answers.push(store.message(&filed) == Some(said(&filed)));
    let mut listed = store.message_ids(0);
    listed.sort();
    answers.push(listed == [filed.clone(), put]);
    (answers, filed)
}

// KP0L6A (608e4a42), 8 December 2026: a line a link brings that is
// older than any it could lawfully bring is kept where one six hours
// old is moved, its day's folder, and never at the top, where every
// reader lists and the watch tells of a file. G2E0EI (c43b4ad2): it
// answers whether the line was held nowhere before by the looks a
// put makes, so one filed and then put, or put and then filed, is
// one line; and each store answers the same, the closed folder's
// road among them.
#[test]
fn each_store_files_a_message_in_its_day_and_answers_as_a_put_does() {
    let wanted = [true, false, false, true, false, true, true];

    let memory = Memory::default();
    let (answers, filed) = filed_and_put(&memory);
    assert_eq!(answers, wanted, "the memory store");
    assert_eq!(memory.filed(), [filed], "which holds it as filed");

    let (_dir, store, messages) = alone();
    let (answers, filed) = filed_and_put(&store);
    assert_eq!(answers, wanted, "folders of the account's alone");
    assert_eq!(
        (
            lies_in(&messages, &filed),
            lies_in(&day_folder(&messages, &filed), &filed)
        ),
        (None, Some(says(&filed, "OSPREY01", "said hours ago"))),
        "it lies at the top, or not in its day's folder as it was said"
    );

    let (_dir, store, messages, own) = worker_store();
    let (answers, filed) = filed_and_put(&store);
    assert_eq!(answers, wanted, "a folder other accounts may write in");
    assert_eq!(
        (
            lies_in(&messages, &filed),
            lies_in(&day_folder(&messages, &filed), &filed),
            lies_in(&own, &filed)
        ),
        (
            None,
            Some(says(&filed, "OSPREY01", "said hours ago")),
            Some(says(&filed, "OSPREY01", "said hours ago"))
        ),
        "it lies at the top, or not in its day's folder with a copy kept of it"
    );
}

// An id that says no time names no day to file it under: refused,
// and nothing is kept.
#[test]
fn a_message_whose_id_says_no_day_is_not_filed() {
    let (_dir, store, _messages) = alone();
    let said = says("no-stamp", "OSPREY01", "word");
    let refused = |filed: std::io::Result<bool>| filed.map_err(|error| error.kind());
    assert_eq!(
        refused(store.file_message("no-stamp", &said)),
        Err(std::io::ErrorKind::InvalidInput),
        "the folders filed it, or failed as something else"
    );
    assert!(store.message_ids(0).is_empty(), "and nothing is held");
    let memory = Memory::default();
    assert_eq!(
        refused(memory.file_message("no-stamp", &said)),
        Err(std::io::ErrorKind::InvalidInput),
        "the memory store filed it, or failed as something else"
    );
    assert!(memory.message_ids(0).is_empty(), "and nothing is held");
}

// The looks a put makes, where the line is held with no put of this
// store's: one the mesh moved into its day's folder, and in a closed
// folder one an end from before the copies wrote, whose words are
// vouched for by keeping them as its copy and written nowhere again.
#[test]
fn a_message_held_already_is_filed_no_second_time_and_one_held_nowhere_is() {
    let (_dir, store, messages) = alone();
    let moved = sent_by("OSPREY01", HOURS, "m1");
    let first = says(&moved, "OSPREY01", "first");
    lay(&day_folder(&messages, &moved), &moved, &first, false);
    let again = says(&moved, "OSPREY01", "again");
    assert!(
        !store.file_message(&moved, &again).expect("asked"),
        "one in its day's folder is held"
    );
    assert_eq!(
        (lies_in(&messages, &moved), store.message(&moved)),
        (None, Some(first)),
        "and is written nowhere again"
    );

    let (_dir, store, messages, own) = worker_store();
    let before = sent_by("OSPREY01", HOURS, "m2");
    let said = says(&before, "OSPREY01", "held before the close");
    lay(&messages, &before, &said, true);
    assert!(
        !store.file_message(&before, &said).expect("asked"),
        "words a file there says already aren't new"
    );
    assert_eq!(
        (
            lies_in(&own, &before),
            lies_in(&day_folder(&messages, &before), &before)
        ),
        (Some(said), None),
        "they are kept as its copy, and nothing is filed"
    );

    // One held nowhere is filed beside them, and nothing of it lies
    // at the top, where a put would write it.
    let fresh = sent_by("OSPREY01", HOURS, "m3");
    let said = says(&fresh, "OSPREY01", "held nowhere");
    assert!(
        store.file_message(&fresh, &said).expect("asked"),
        "one held nowhere is new"
    );
    assert_eq!(
        (
            lies_in(&messages, &fresh),
            lies_in(&day_folder(&messages, &fresh), &fresh)
        ),
        (None, Some(said)),
        "it lies at the top, or not in its day's folder"
    );
}

// Council 000136 (F2, F20): what says a line was filed is a word only
// a node writes, as where it was said or heard is, and the closed
// folder took it from any account: a seat's line laid at the top
// saying so was heard on its own machine and sent by no link.
#[test]
fn a_file_another_account_laid_saying_it_was_filed_is_no_message() {
    let (_dir, store, messages, _own) = worker_store();
    hold_here(&store, "s-osprey", "OSPREY01");
    let plain = sent_by("OSPREY01", 8_000, "f0");
    let id = sent_by("OSPREY01", 8_000, "f1");
    let mut said = says(&id, "OSPREY01", "word");
    said["filed"] = json!(true);
    lay(&messages, &id, &said, true);
    lay(&messages, &plain, &says(&plain, "OSPREY01", "word"), true);
    assert_eq!(
        (store.message(&id), store.message_ids(0)),
        (None, vec![plain]),
        "the word that it was filed is no worker's to say, and the same line without it is"
    );
}

// Council 000136 (F10, F21): a link files a line saying it was filed,
// and the closed folder weighed those words, that one among them,
// against a file standing there with no copy, which never says it:
// the line was written a second time, into its day's folder. The
// word is no part of what is weighed, so the words are kept as the
// copy of the file that stands and nothing more is written.
//
// Council 000137 (F1, F6, F12, F14): a file that stands with no
// copy is one this store took from nobody, here one of a sender
// held by no presence, so the line is told to nobody still. Its
// copy says it was filed, as the link filed it.
#[test]
fn a_file_with_no_copy_that_says_a_filed_lines_words_is_filed_once_and_filed_still() {
    let (_dir, store, messages, own) = worker_store();
    let before = sent_by("OSPREY01", HOURS, "f2");
    let said = says(&before, "OSPREY01", "laid before the link said it");
    lay(&messages, &before, &said, true);
    assert_eq!(
        store.message(&before),
        None,
        "a file of a sender nobody holds here is no message"
    );
    let mut filed = said.clone();
    filed["filed"] = json!(true);
    assert!(
        !store.file_message(&before, &filed).expect("asked"),
        "words a file there says already aren't new, said as filed or not"
    );
    assert_eq!(
        (
            lies_in(&own, &before),
            lies_in(&day_folder(&messages, &before), &before),
            store.message(&before)
        ),
        (Some(filed.clone()), None, Some(filed)),
        "they are kept as its copy, filed, and no second file is written"
    );
}

// Council 000137 (F5): the stores a link files into in its tests
// keep a line as given, so nothing showed that the folders do. Pinned
// as main does it, in a closed folder and in one of the account's
// alone: a line filed anew reads back saying it was filed, by its
// id and in its day's file, and is listed.
#[test]
fn a_line_filed_anew_reads_back_as_filed_and_is_listed() {
    let (_dir, closed, messages, _own) = worker_store();
    let (_alone_dir, alone, alone_messages) = alone();
    for (store, messages) in [(&closed, &messages), (&alone, &alone_messages)] {
        let id = sent_by("OSPREY01", HOURS, "f5");
        let mut filed = says(&id, "OSPREY01", "a line");
        filed["filed"] = json!(true);
        assert!(
            store.file_message(&id, &filed).expect("asked"),
            "a line filed anew is new"
        );
        assert_eq!(
            (
                store.message(&id),
                lies_in(&day_folder(messages, &id), &id),
                store.message_ids(0).contains(&id)
            ),
            (Some(filed.clone()), Some(filed), true),
            "it reads as filed by its id and in its day's file, and is listed"
        );
    }
}
