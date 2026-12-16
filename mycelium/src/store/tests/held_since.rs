//! The record of what was held back from a machine as a keep moves
//! it: what moved is added as a line beside the record, and the
//! record is written whole only where a line can't hold the change
//! or is in doubt.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::held::{MINUTE, held_since, kept, kept_sent, now, said_since};
use crate::store::Store;
use crate::store::folders::Folders;

/// The file of lines beside kestrel's record in `claims`.
fn lines_in(claims: &Path) -> PathBuf {
    claims.join("kestrel.heldsince")
}

/// The store over the folders beside `claims` opened anew, as a
/// node that starts again opens it: it holds nothing of what the
/// store before it found or wrote.
fn anew(claims: &Path) -> Folders {
    let mesh = claims.with_file_name("mesh");
    Folders::open(&mesh, claims).expect("the folders open again")
}

/// A store that kept kestrel's record whole, by the one of six
/// messages of its hour that isn't held back, and then one id more
/// as a line beside it: the store, its claims, the six, and what is
/// held with the id the line named.
fn kept_with_a_line() -> (
    tempfile::TempDir,
    Folders,
    PathBuf,
    Vec<String>,
    BTreeSet<String>,
) {
    let (dir, store, claims, _messages) = kept();
    let sent: Vec<String> = (0..6)
        .map(|nth| kept_sent(&store, 5 * MINUTE, nth))
        .collect();
    let mut held: BTreeSet<String> = sent.iter().skip(1).cloned().collect();
    store
        .keep_held_back("kestrel", &held, 0)
        .expect("the record is kept");
    held.insert(held_since(9));
    store
        .keep_held_back("kestrel", &held, 0)
        .expect("one more is kept");
    (dir, store, claims, sent, held)
}

// A node many machines link wrote each machine's record whole each
// minute, 40 KB for the busiest, where a minute moved 79 of the
// 1,091 ids it named (K205V7, cb5e4c89). A keep adds what moved as
// a line beside the record, and a read takes the whole and its
// lines.
#[test]
fn a_keep_adds_what_moved_as_a_line_beside_the_record() {
    let (_dir, store, claims, _messages) = kept();
    let sent: Vec<String> = (0..6)
        .map(|nth| kept_sent(&store, 5 * MINUTE, nth))
        .collect();
    let mut held: BTreeSet<String> = sent.iter().skip(1).cloned().collect();
    store
        .keep_held_back("kestrel", &held, 0)
        .expect("the record is kept");
    let record = claims.join("kestrel.held");
    let whole = fs::read(&record).expect("the record reads");

    held.insert(held_since(9));
    store
        .keep_held_back("kestrel", &held, 0)
        .expect("one more is kept");

    assert_eq!(
        fs::read(&record).expect("the record reads"),
        whole,
        "the record is written whole again for one id more"
    );
    let lines = fs::read_to_string(lines_in(&claims)).unwrap_or_default();
    assert!(
        lines.lines().count() == 2 && lines.len() < 200,
        "what moved isn't one short line under the line naming its whole: {lines:?}"
    );
    assert_eq!(
        anew(&claims).held_back("kestrel", 0),
        held,
        "a store opened anew reads other than the whole with its line"
    );
    assert_eq!(
        store.held_back("kestrel", 0),
        held,
        "the store that kept it reads other than what it kept"
    );
}

// A line says what is named no more as well as what came to be:
// one held back that isn't any longer, and one that wasn't and is.
// Where the record turns from one kept by what isn't held back to
// one kept by what is, no line holds that, and it is written whole
// with its lines taken away.
#[test]
fn a_line_takes_from_the_record_what_it_names_no_more() {
    let (_dir, store, claims, sent, mut held) = kept_with_a_line();
    let record = claims.join("kestrel.held");
    let whole = fs::read(&record).expect("the record reads");
    let (unheld, let_go) = (sent.first().expect("six"), sent.get(1).expect("six"));

    held.remove(let_go);
    held.insert(unheld.clone());
    store
        .keep_held_back("kestrel", &held, 0)
        .expect("the two that moved are kept");
    assert!(
        lines_in(&claims).is_file() && fs::read(&record).ok() == Some(whole.clone()),
        "the two that moved weren't kept as a line beside the whole"
    );
    assert_eq!(
        anew(&claims).held_back("kestrel", 0),
        held,
        "one let go is read as held still, or one held since isn't"
    );

    let few: BTreeSet<String> = sent.iter().take(1).cloned().collect();
    store
        .keep_held_back("kestrel", &few, 0)
        .expect("the few left are kept");
    assert!(
        !lines_in(&claims).exists() && fs::read(&record).ok() != Some(whole),
        "a record that turned to naming what is held wasn't written whole, its lines gone"
    );
    assert_eq!(
        anew(&claims).held_back("kestrel", 0),
        few,
        "the record written whole reads other than the few held"
    );
}

// A link keeps as what it holds moves, and the record may still say
// the same: one more held of the hour is named by neither list.
// Nothing is written then, where the whole was written again. The
// clock a keep's listing is shared by stands still, so the second
// keep lists nothing anew.
#[tokio::test(start_paused = true)]
async fn a_keep_that_moves_nothing_of_the_record_writes_nothing() {
    let (_dir, store, claims, _sent, held) = kept_with_a_line();
    let wrote = |file: &Path| {
        let found = fs::metadata(file).expect("the file stands");
        (found.ino(), found.len(), found.modified().ok())
    };
    let record = claims.join("kestrel.held");
    let (whole, lines) = (wrote(&record), wrote(&lines_in(&claims)));

    store
        .keep_held_back("kestrel", &held, 0)
        .expect("the same is kept again");

    assert_eq!(
        (wrote(&record), wrote(&lines_in(&claims))),
        (whole, lines),
        "a keep of what the record says already wrote the whole or a line"
    );
}

// Lines name the whole they follow by the hash of its bytes. A whole
// another wrote since, as a build from before the lines does, holds
// none of them: they are passed over, and the next keep writes the
// whole anew and takes them away.
#[test]
fn lines_that_follow_another_whole_are_passed_over() {
    let (_dir, _store, claims, sent, _held) = kept_with_a_line();
    let record = claims.join("kestrel.held");
    assert!(lines_in(&claims).is_file(), "no line was kept beside it");
    let unheld = sent.first().expect("six");
    // A millisecond on, so its bytes are no whole the store wrote
    // even where the case runs inside one millisecond.
    let other = json!({"at": now() + 1, "but": [unheld], "and": []});
    fs::write(&record, other.to_string()).expect("another whole is written");
    let mut held: BTreeSet<String> = sent.iter().skip(1).cloned().collect();

    let again = anew(&claims);
    assert_eq!(
        again.held_back("kestrel", 0),
        held,
        "a line that follows the whole before was laid on this one"
    );
    held.insert(held_since(11));
    again
        .keep_held_back("kestrel", &held, 0)
        .expect("one more is kept");
    assert!(
        !lines_in(&claims).exists(),
        "lines that follow no whole that stands weren't taken away"
    );
    assert_eq!(
        anew(&claims).held_back("kestrel", 0),
        held,
        "the whole written over them reads other than what was kept"
    );
}

// Each line is what moved from the record the lines before it made,
// so one that doesn't read is passed over with each after it, which
// is said, and a last line with no end was never whole on the disk.
// The next keep writes the whole.
#[test]
fn a_line_that_doesnt_read_is_passed_over_with_those_after_it() {
    let (_dir, _store, claims, _sent, mut held) = kept_with_a_line();
    let after = format!(r#"{{"and":{{"{}":true}}}}"#, held_since(12));
    let lines = fs::read_to_string(lines_in(&claims)).unwrap_or_default();
    let lines = format!("{lines}{{no line\n{after}\n{after}");
    fs::write(lines_in(&claims), lines).expect("the lines are written");
    let before = crate::lines::said().len();

    let again = anew(&claims);
    assert_eq!(
        again.held_back("kestrel", 0),
        held,
        "the lines before the one that doesn't read weren't laid, or one after it was"
    );
    let passed = "a line of kestrel.heldsince, which keeps what moved of what was held back \
                  from kestrel since its record was written whole, doesn't read, so it and \
                  each line after it, 2 in all, are passed over, and the record is read as \
                  the lines before them leave it";
    let said = said_since(before);
    assert!(
        said.iter().any(|line| line == passed),
        "the lines passed over aren't said: {said:?}"
    );
    held.insert(held_since(13));
    again
        .keep_held_back("kestrel", &held, 0)
        .expect("one more is kept");
    assert!(
        !lines_in(&claims).exists(),
        "a line was added after one that doesn't read"
    );
    assert_eq!(
        anew(&claims).held_back("kestrel", 0),
        held,
        "the whole written over them reads other than what was kept"
    );
}

// Lines may run to the whole's bytes, and to 16 KiB under a whole
// smaller than that: past it the whole is written and they are
// taken away, so a read never takes more lines than that.
#[test]
fn lines_past_their_bound_have_the_record_written_whole() {
    let (_dir, store, claims, _sent, mut held) = kept_with_a_line();
    let record = claims.join("kestrel.held");
    let size = |file: &Path| fs::metadata(file).map_or(0, |found| found.len());
    let mut longest = 0;
    let mut wholes = 0;
    let mut last = fs::read(&record).expect("the record reads");

    for keep in 0..16 {
        held.extend((0..60).map(|nth| held_since(100 + keep * 60 + nth)));
        store
            .keep_held_back("kestrel", &held, 0)
            .expect("sixty more are kept");
        longest = longest.max(size(&lines_in(&claims)));
        let stands = fs::read(&record).expect("the record reads");
        if stands != last {
            wholes += 1;
            last = stands;
            assert!(
                !lines_in(&claims).exists(),
                "the whole was written at keep {keep} and its lines stand"
            );
        }
    }

    assert!(
        longest > 8 * 1024 && longest <= 16 * 1024 && wholes == 2,
        "sixteen keeps of 2 KiB each wrote the whole {wholes} times, with {longest} bytes of \
         lines at the most"
    );
    assert_eq!(
        anew(&claims).held_back("kestrel", 0),
        held,
        "what was kept through whole and lines reads other than all of it"
    );
}

// A file of lines that is no plain file is read by none: that is
// said, and the record is read as it was written whole.
#[test]
fn lines_that_are_no_file_are_said_and_the_whole_is_read() {
    let (_dir, store, claims, _messages) = kept();
    let sent: Vec<String> = (0..6)
        .map(|nth| kept_sent(&store, 5 * MINUTE, nth))
        .collect();
    let held: BTreeSet<String> = sent.iter().skip(1).cloned().collect();
    store
        .keep_held_back("kestrel", &held, 0)
        .expect("the record is kept");
    fs::create_dir(lines_in(&claims)).expect("a folder in the lines' place");
    let before = crate::lines::said().len();

    let read = anew(&claims).held_back("kestrel", 0);

    let unread = "what moved of what was held back from kestrel since its record was written \
                  whole, kept in kestrel.heldsince, can't be read, so the record is read as \
                  it was written whole: ";
    let said = said_since(before);
    assert!(
        read == held && said.iter().any(|line| line.starts_with(unread)),
        "the whole isn't read, or the lines that can't be aren't said: {read:?}, {said:?}"
    );
}
