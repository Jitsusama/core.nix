//! How a node asks for its machine's stop once its keeper releases
//! it, in cases: what root's file must say to name the place of a
//! keeper's word, what lies there is taken as one, that the count
//! runs only while the word lies as it did and nothing is on the
//! machine, what the log is told, and that an asking keeps its line
//! first and then lays the request a look would, saying why.

use std::cell::Cell;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::Timestamp;
use serde_json::{Value, json};
use tokio::time::Instant;

use super::armed::{folder, lay, me};
use crate::node::stops_starts::released::{
    Count, QUIET, READ_EVERY, Word, done, place_as, read_as, word_at,
};
use crate::node::stops_starts::stops_itself::{Arms, Ended, arms_as};
use crate::node::tests::holding_skiff;
use crate::node::{Processes, Shared};
use crate::store::memory::Memory;

// And which taints keep it up no more.
mod tolerates;

/// When the asking of [`done`]'s cases is made.
const ASKED: &str = "2026-12-16T09:00:00Z";

/// The file under `dir` that would arm a node to ask for its own
/// machine's stop, in a folder held as root's would be, not yet laid.
fn arming(dir: &Path) -> PathBuf {
    folder(dir).with_file_name("stops-itself")
}

/// A folder under `dir` as a keeper's would be, and the place in it
/// its word goes, not yet laid.
fn keepers(dir: &Path) -> PathBuf {
    let folder = dir.join("kept-runs");
    fs::create_dir(&folder).expect("the folder");
    folder.join("released")
}

/// A reading that finds root's file naming `place`, and `word`
/// lying there.
fn reading(place: &Path, word: Word) -> (Result<Option<PathBuf>, String>, Option<Word>) {
    (Ok(Some(place.to_owned())), Some(word))
}

/// A keeper's word for skiff, whole.
fn word() -> Word {
    Word::Lies("released skiff\nby its keeper\n".to_owned())
}

/// What keeps a machine up with nothing on it.
fn nothing() -> Vec<String> {
    Vec::new()
}

// Root's file names the place of a keeper's word by one line, the
// word, a space and a path from the root, beside the lines that
// name machines; it arms a node for this only where it names the
// node's own machine too. Two such lines are a file not taken, the
// word alone on a line is a machine's name as any, and the file
// arms the node to ask by its looks as it did.
#[test]
fn roots_file_names_the_place_of_a_keepers_word_by_one_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = arming(dir.path());
    assert_eq!(place_as(&file, me(), "skiff"), Ok(None), "no file");
    let place = Some(PathBuf::from("/kept-runs/released"));
    for (said, named) in [
        (
            "stops-itself\nskiff\nreleased /kept-runs/released\n",
            &place,
        ),
        ("stops-itself\nreleased /kept-runs/released\nskiff", &place),
        ("stops-itself\nskiff\n", &None),
        (
            "stops-itself\nosprey\nreleased /kept-runs/released\n",
            &None,
        ),
        ("stops-itself\nskiff\nreleased\n", &None),
    ] {
        lay(&file, said);
        assert_eq!(
            &place_as(&file, me(), "skiff"),
            &Ok(named.clone()),
            "{said:?}"
        );
    }
    for (said, why) in [
        (
            "stops-itself\nskiff\nreleased /one\nreleased /two\n",
            "more than one place",
        ),
        (
            "stops-itself\nskiff\nreleased kept-runs/released\n",
            "could be no machine's name",
        ),
        (
            "armed\nskiff\nreleased /kept-runs/released\n",
            "another word",
        ),
    ] {
        lay(&file, said);
        let read = place_as(&file, me(), "skiff");
        assert!(
            matches!(&read, Err(untaken) if untaken.contains(why)),
            "{said:?}: {read:?}"
        );
    }
    lay(&file, "stops-itself\nskiff\nreleased /kept-runs/released\n");
    assert_eq!(
        arms_as(&file, me(), "skiff"),
        Arms::On,
        "a file that names a place arms the node's looks as before"
    );
    lay(&file, "stops-itself\nreleased\n");
    assert_eq!(
        arms_as(&file, me(), "released"),
        Arms::On,
        "the word alone names a machine"
    );
}

// What lies where a keeper's word goes is taken only as a plain
// file, past no link, of 4,096 bytes at the most, whose first line
// reads the word and the machine's own name: a word for another
// machine, as one copied with an image is, releases nothing.
#[test]
fn a_keepers_word_is_taken_only_where_it_names_the_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let place = keepers(dir.path());
    assert_eq!(word_at(&place, "skiff"), Word::None, "no file");
    let whole = "released skiff\nby its keeper\nat 1797590000\nwhy ten minutes empty\n";
    fs::write(&place, whole).expect("the word");
    fs::set_permissions(&place, fs::Permissions::from_mode(0o664)).expect("its mode");
    assert_eq!(
        word_at(&place, "skiff"),
        Word::Lies(whole.to_owned()),
        "its keeper's, whoever may write it"
    );
    fs::write(&place, "released skiff").expect("the word");
    assert_eq!(
        word_at(&place, "skiff"),
        Word::Lies("released skiff".to_owned()),
        "its one line not ended"
    );
    for (said, why) in [
        ("released osprey\nby its keeper\n", "this machine's name"),
        ("released\nskiff\n", "this machine's name"),
        ("released skiff osprey\n", "this machine's name"),
        ("stops-itself\nskiff\n", "this machine's name"),
        ("", "this machine's name"),
    ] {
        fs::write(&place, said).expect("the word");
        let read = word_at(&place, "skiff");
        assert!(
            matches!(&read, Word::Untaken(untaken) if untaken.contains(why)),
            "{said:?}: {read:?}"
        );
    }
    let long = format!("released skiff\n{}", "a".repeat(4096));
    fs::write(&place, long).expect("the word");
    let read = word_at(&place, "skiff");
    assert!(
        matches!(&read, Word::Untaken(why) if why.contains("more than 4096 bytes")),
        "too long: {read:?}"
    );
    fs::remove_file(&place).expect("the word gone");
    let elsewhere = dir.path().join("elsewhere");
    fs::write(&elsewhere, whole).expect("a word elsewhere");
    std::os::unix::fs::symlink(&elsewhere, &place).expect("a link");
    let read = word_at(&place, "skiff");
    assert!(
        matches!(&read, Word::Untaken(why) if why.contains("a link")),
        "a link: {read:?}"
    );
    fs::remove_file(&place).expect("the link gone");
    fs::create_dir(&place).expect("a folder");
    let read = word_at(&place, "skiff");
    assert!(
        matches!(&read, Word::Untaken(why) if why.contains("plain file")),
        "a folder: {read:?}"
    );
}

// A node asks once nothing has been on its machine for 300 s
// together with its keeper's word lying as it did, and no sooner:
// anything on the machine, a word that reads otherwise and a word
// gone each begin the count again, whatever the realm's looks say.
#[test]
fn a_released_machine_is_due_once_nothing_is_on_it_for_300_s_together() {
    let place = Path::new("/kept-runs/released");
    let began = Instant::now();
    let after = |seconds: u64| began + Duration::from_secs(seconds);
    let mut count = Count::default();
    let due = |count: &mut Count, word: Word, keeps: &[&str], at: Instant| {
        let keeps: Vec<String> = keeps.iter().map(|&one| one.to_owned()).collect();
        count.takes(reading(place, word), || keeps, at).0
    };
    assert!(!due(&mut count, word(), &[], after(0)), "as it is released");
    assert!(!due(&mut count, word(), &[], after(299)), "a second short");
    assert!(due(&mut count, word(), &[], after(300)), "300 s together");
    assert!(due(&mut count, word(), &[], after(330)), "and after");

    assert!(
        !due(&mut count, word(), &["runs"], after(360)),
        "a run in hand"
    );
    assert!(
        !due(&mut count, word(), &[], after(390)),
        "the count begins again once nothing is on it"
    );
    assert!(!due(&mut count, word(), &[], after(689)), "a second short");
    assert!(due(&mut count, word(), &[], after(690)), "300 s from then");

    let again = Word::Lies("released skiff\nby its keeper\nat a later second\n".to_owned());
    assert!(
        !due(&mut count, again.clone(), &[], after(720)),
        "a word that reads otherwise begins it again"
    );
    assert!(
        due(&mut count, again.clone(), &[], after(1020)),
        "its 300 s"
    );

    assert!(
        !due(&mut count, Word::None, &[], after(1050)),
        "a word gone"
    );
    assert!(
        !due(&mut count, again.clone(), &[], after(1080)),
        "a word laid again begins it again"
    );
    assert!(!due(&mut count, again.clone(), &[], after(1379)), "short");
    assert!(due(&mut count, again, &[], after(1380)), "its 300 s");

    let untaken = Word::Untaken("it isn't a plain file".to_owned());
    assert!(!due(&mut count, untaken, &[], after(2000)), "not taken");
    assert_eq!(QUIET, Duration::from_secs(300), "five minutes");
    assert_eq!(READ_EVERY, Duration::from_secs(30), "read each half minute");
}

// The node's log is told once as root's file names a place, as its
// keeper's word comes, isn't taken, changes and goes, and as what
// keeps the machine up changes; a reading that finds the same says
// nothing.
#[test]
fn the_log_is_told_once_as_the_place_the_word_and_what_keeps_it_change() {
    let place = Path::new("/kept-runs/released");
    let now = Instant::now();
    let mut count = Count::default();
    let mut told = |read, keeps: &[&str]| {
        let keeps: Vec<String> = keeps.iter().map(|&one| one.to_owned()).collect();
        count.takes(read, || keeps, now).1
    };
    assert_eq!(
        told((Ok(None), None), &[]),
        [] as [String; 0],
        "none named, none before"
    );
    let said = told((Ok(Some(place.to_owned())), Some(Word::None)), &[]);
    assert_eq!(
        said,
        [
            "asks for its own machine to be stopped once its keeper releases it: root armed it, \
          by the file at /etc/mycelium/stops-itself, to ask so where its keeper's released \
          word lies at /kept-runs/released and nothing is on it for 300 s together"
        ],
        "a place named"
    );
    assert_eq!(
        told(reading(place, Word::None), &[]),
        [] as [String; 0],
        "the same"
    );
    assert_eq!(
        told(reading(place, word()), &["sessions", "runs"]),
        [
            "its keeper released this machine, by the word at /kept-runs/released",
            "left its own machine up, which its keeper released; what keeps it up: sessions, \
             runs",
        ],
        "its word comes with work on the machine"
    );
    assert_eq!(
        told(reading(place, word()), &["sessions", "runs"]),
        [] as [String; 0],
        "the same"
    );
    assert_eq!(
        told(reading(place, word()), &["runs"]),
        ["left its own machine up, which its keeper released; what keeps it up: runs"],
        "what keeps it changes"
    );
    assert_eq!(
        told(reading(place, word()), &[]),
        [] as [String; 0],
        "nothing on it"
    );
    assert_eq!(
        told(reading(place, word()), &["runs"]),
        ["left its own machine up, which its keeper released; what keeps it up: runs"],
        "a run again"
    );
    let untaken = Word::Untaken("it isn't a plain file".to_owned());
    assert_eq!(
        told(reading(place, untaken), &[]),
        ["takes no released word at /kept-runs/released: it isn't a plain file"],
        "a word not taken"
    );
    assert_eq!(
        told(reading(place, word()), &[]),
        ["its keeper released this machine, by the word at /kept-runs/released"],
        "taken again"
    );
    assert_eq!(
        told(reading(place, Word::None), &[]),
        ["its keeper's released word at /kept-runs/released is gone"],
        "gone"
    );
    assert_eq!(
        told(
            (Err("its group or anyone may write it".to_owned()), None),
            &[]
        ),
        [
            "asks for its own machine to be stopped at no word of its keeper's, since the \
          file at /etc/mycelium/stops-itself isn't taken: its group or anyone may write it"
        ],
        "root's file not taken"
    );
    assert_eq!(
        told((Ok(None), None), &[]),
        [
            "asks no more for its own machine to be stopped once its keeper releases it: the \
          file at /etc/mycelium/stops-itself doesn't arm it for that"
        ],
        "no place named any longer"
    );
}

// A node whose root's file names no place for a keeper's word, as
// the laptop's and every machine that seats sessions, reads that
// file and nothing more at a reading, and weighs nothing: no word
// is read, what keeps its machine up isn't asked, its log is told
// nothing and no count runs.
#[test]
fn a_file_that_names_no_place_has_no_word_read_and_nothing_weighed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = arming(dir.path());
    let (words, weighed) = (Cell::new(0_u32), Cell::new(0_u32));
    let mut count = Count::default();
    let began = Instant::now();
    for (minute, said) in [None, Some("stops-itself\nskiff\n"), Some("stops-itself\n")]
        .into_iter()
        .enumerate()
    {
        if let Some(said) = said {
            lay(&file, said);
        }
        let read = read_as((&file, me()), "skiff", |_, _| {
            words.set(words.get() + 1);
            word()
        });
        assert_eq!(read, (Ok(None), None), "{said:?}");
        let at = began + Duration::from_secs(600 * minute as u64);
        let (due, told) = count.takes(
            read,
            || {
                weighed.set(weighed.get() + 1);
                nothing()
            },
            at,
        );
        assert!(!due, "{said:?}");
        assert_eq!(told, [] as [String; 0], "{said:?}");
    }
    assert_eq!(words.get(), 0, "no word is read");
    assert_eq!(weighed.get(), 0, "nothing is weighed");

    let place = keepers(dir.path());
    lay(
        &file,
        &format!("stops-itself\nskiff\nreleased {}\n", place.display()),
    );
    let read = read_as((&file, me()), "skiff", |at, own| {
        words.set(words.get() + 1);
        word_at(at, own)
    });
    assert_eq!(read, (Ok(Some(place.clone())), Some(Word::None)));
    let (due, _) = count.takes(read, || unreachable!("no word lies"), began);
    assert!(!due, "no word");
    assert_eq!(words.get(), 1, "the word is read where a place is named");
}

// An asking by its keeper's word keeps its line first, in a day's
// file in the folder of its requests, which it makes for the node's
// user alone, and then lays the request a look's asking would,
// saying why; a later one takes its place.
#[test]
fn an_asking_keeps_its_line_and_then_lays_the_request_saying_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    assert_eq!(done(dir.path(), ASKED, "skiff"), Ended::Asked);
    let asks = dir.path().join("stops-itself");
    let held = fs::metadata(&asks)
        .expect("the folder")
        .permissions()
        .mode();
    assert_eq!(held & 0o777, 0o700, "its folder is its user's alone");
    let second = ASKED.parse::<Timestamp>().expect("a time").as_second();
    assert_eq!(
        fs::read_to_string(asks.join("request")).ok(),
        Some(format!(
            "stops-itself skiff {second} its keeper released it and nothing is on it\n"
        )),
        "its request"
    );
    let kept = fs::read_to_string(asks.join("2026-12-16.jsonl")).expect("the day's file");
    let lines: Vec<Value> = (kept.lines())
        .map(|line| serde_json::from_str(line).expect("a line"))
        .collect();
    assert_eq!(
        lines,
        [json!({
            "at": ASKED, "machine": "skiff", "word": "stops-itself",
            "stops_itself": "asked", "released": true,
        })],
        "its line"
    );
    let mut names: Vec<_> = fs::read_dir(&asks)
        .expect("the folder")
        .map(|one| one.expect("a name").file_name())
        .collect();
    names.sort();
    assert_eq!(names, ["2026-12-16.jsonl", "request"], "and nothing more");

    let later = "2026-12-16T09:20:00Z";
    assert_eq!(done(dir.path(), later, "skiff"), Ended::Asked);
    assert_eq!(
        fs::read_to_string(asks.join("request")).ok(),
        Some(format!(
            "stops-itself skiff {} its keeper released it and nothing is on it\n",
            second + 1200
        )),
        "a later asking's request takes its place"
    );
}

// No request is laid through a link that stands where its folder
// goes, nor where the state folder is none: the asking ends unlaid,
// saying why.
#[test]
fn no_request_is_laid_through_a_link_or_into_no_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir(&elsewhere).expect("a folder");
    std::os::unix::fs::symlink(&elsewhere, dir.path().join("stops-itself")).expect("a link");
    let ended = done(dir.path(), ASKED, "skiff");
    assert!(matches!(ended, Ended::Unlaid(_)), "a link: {ended:?}");
    assert_eq!(
        fs::read_dir(&elsewhere).expect("the folder").count(),
        0,
        "nothing is laid through the link"
    );
    let ended = done(&dir.path().join("nowhere"), ASKED, "skiff");
    assert!(matches!(ended, Ended::Unlaid(_)), "no folder: {ended:?}");
}

// A node whose root's file names its machine and a place lays its
// request once its keeper's word has lain there 300 s with nothing
// on its machine, a second short of that lays none, a run in hand
// begins the 300 s again, and it asks again no sooner than twenty
// minutes after. What keeps the machine up is the case's to say:
// a node's own weighing reads the machine the case runs on.
#[tokio::test(start_paused = true)]
async fn a_node_asks_at_300_s_of_its_keepers_word_and_again_twenty_minutes_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir.path(), Memory::default(), None, processes);
    let file = arming(dir.path());
    let place = keepers(dir.path());
    fs::write(&place, "released skiff\nby its keeper\n").expect("the word");
    lay(
        &file,
        &format!("stops-itself\nskiff\nreleased {}\n", place.display()),
    );
    let asks = dir.path().join("stops-itself");
    let asked = || {
        let day = Timestamp::now().to_zoned(jiff::tz::TimeZone::UTC).date();
        fs::read_to_string(asks.join(format!("{day}.jsonl"))).map_or(0, |kept| kept.lines().count())
    };
    let mut count = Count::default();
    for (wait, on_it, lines, when) in [
        (0, false, 0, "as its word is read"),
        (200, true, 0, "a run in hand"),
        (300, true, 0, "a run in hand 300 s on"),
        (0, false, 0, "the run gone"),
        (299, false, 0, "a second short of 300 s from then"),
        (1, false, 1, "300 s together"),
        (1199, false, 1, "a second short of twenty minutes on"),
        (1, false, 2, "twenty minutes on"),
    ] {
        tokio::time::advance(Duration::from_secs(wait)).await;
        let keeps = move |_: &Shared<Memory>| {
            if on_it {
                vec!["runs".to_owned()]
            } else {
                nothing()
            }
        };
        skiff
            .released_by((&file, me()), keeps, &mut count, dir.path())
            .await;
        assert_eq!(asked(), lines, "{when}");
        assert_eq!(asks.join("request").exists(), lines > 0, "{when}");
    }
    let request = fs::read_to_string(asks.join("request")).expect("its request");
    assert!(
        request.starts_with("stops-itself skiff ")
            && request.ends_with(" its keeper released it and nothing is on it\n"),
        "{request:?}"
    );
}

// A node asks nothing where root's file names no place, nor before
// its keeper's word has lain 300 s: no folder is made and no
// request laid.
#[tokio::test]
async fn a_node_lays_nothing_where_no_place_is_named_nor_before_300_s() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir.path(), Memory::default(), None, processes);
    let file = arming(dir.path());
    let place = keepers(dir.path());
    fs::write(&place, "released skiff\nby its keeper\n").expect("the word");
    let mut count = Count::default();

    lay(&file, "stops-itself\nskiff\n");
    skiff
        .released_as((&file, me()), &mut count, dir.path())
        .await;
    lay(
        &file,
        &format!("stops-itself\nskiff\nreleased {}\n", place.display()),
    );
    for _ in 0..2 {
        skiff
            .released_as((&file, me()), &mut count, dir.path())
            .await;
    }
    assert!(
        !dir.path().join("stops-itself").exists(),
        "nothing is laid, nor its folder made"
    );
}

// What the log is told as root's file arms the node for its
// keeper's word no more is so whichever way that came: a file that
// names a place and another machine, a file that names no place and
// no file each read alike, and none is said to name no place.
#[test]
fn the_log_says_the_file_arms_it_no_more_whichever_way_that_came() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = arming(dir.path());
    let now = Instant::now();
    let mut count = Count::default();
    let told = |count: &mut Count| {
        let read = read_as((&file, me()), "skiff", |_, _| Word::None);
        count.takes(read, nothing, now).1
    };
    for unarmed in [
        Some("stops-itself\nosprey\nreleased /kept-runs/released\n"),
        Some("stops-itself\nskiff\n"),
        None,
    ] {
        lay(&file, "stops-itself\nskiff\nreleased /kept-runs/released\n");
        assert_eq!(told(&mut count).len(), 1, "armed before {unarmed:?}");
        match unarmed {
            Some(said) => lay(&file, said),
            None => fs::remove_file(&file).expect("the file gone"),
        }
        assert_eq!(
            told(&mut count),
            [
                "asks no more for its own machine to be stopped once its keeper releases it: the \
                 file at /etc/mycelium/stops-itself doesn't arm it for that"
            ],
            "{unarmed:?}"
        );
    }
}
