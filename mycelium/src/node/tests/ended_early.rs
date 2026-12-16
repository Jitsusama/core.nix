//! A sprout whose program ended before a session of it was present:
//! what its asker is told of the one last line that program drew, and
//! where the line is kept from them. The holder is a stand-in, and how
//! the program ended is written as a holder keeps it.

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use super::{PATIENCE, forking_skiff, given_after, holder_given, sprout_on_skiff};
use crate::hold::outcome::{self, Outcome};
use crate::node::Shared;
use crate::store::memory::Memory;
use crate::wire::{Answer, By, Sprout};

mod afar;

/// What a sprout that named no start is told it can do, where its
/// program ended early.
const ELSEWHERE: &str = "; a sprout asked again naming another machine begins it elsewhere";

/// What follows why a named sprout's session wasn't present.
const NAME_STAYS: &str = "; its name stays held to that start for the hour it counts, so asking \
                          again under it begins nothing more, and a sprout under another name \
                          begins anew";

/// How the program held as `held` ended of itself, a moment after its
/// hold began now, having drawn `drawn`, as its holder keeps it.
fn ended(held: &str, drawn: &[&str]) -> Outcome {
    Outcome {
        id: held.to_owned(),
        command: vec!["pi".to_owned()],
        since: jiff::Timestamp::now().to_string(),
        at: "2026-12-03T19:00:01Z".to_owned(),
        code: Some(127),
        signal: None,
        tail: drawn.iter().map(|line| (*line).to_owned()).collect(),
        asked: false,
        typed: false,
        pid: None,
        counted: None,
    }
}

/// What `skiff` answers `asked`, a sprout begun in `dir` and waited on
/// `patience`, whose holder keeps `kept` of the hold it began before
/// it lets go: the hold, and the refusal.
async fn refused_by(
    skiff: &Shared<Memory>,
    dir: &Path,
    asked: (Sprout, Duration),
    kept: impl FnOnce(&str) -> Outcome,
) -> (String, String) {
    let keeps = |folder: &Path, held: &str| {
        outcome::write(folder, &kept(held)).expect("how it ended is kept");
    };
    refused_as(skiff, dir, asked, keeps).await
}

/// What `skiff` answers as [`refused_by`] says, its holder keeping its
/// end by `keeps`, given the folder of held sessions and the hold.
async fn refused_as(
    skiff: &Shared<Memory>,
    dir: &Path,
    asked: (Sprout, Duration),
    keeps: impl FnOnce(&Path, &str),
) -> (String, String) {
    let keeps = |folder: &Path, held: &str| -> Option<Again> {
        keeps(folder, held);
        None
    };
    refused_twice(skiff, dir, asked, keeps).await
}

/// A holder's later keeping of its end, where a case has one: whether
/// it kept it, or the node has yet to do what the keeping waits on.
type Again = Box<dyn FnMut() -> bool>;

/// What `skiff` answers as [`refused_as`] says, where `keeps` may hand
/// back a later keeping of the end. What `keeps` leaves is then no end
/// the node can take as whole, and the later one is kept by this case
/// itself, between waits on the one answer, so no thread and no clock
/// sets which comes first.
async fn refused_twice(
    skiff: &Shared<Memory>,
    dir: &Path,
    (asked, patience): (Sprout, Duration),
    keeps: impl FnOnce(&Path, &str) -> Option<Again>,
) -> (String, String) {
    let sprouting = skiff.sprouted_within(asked, patience);
    tokio::pin!(sprouting);
    let given = holder_given(dir, &mut sprouting).await;
    let held = given_after(&given, "--id").to_owned();
    let folder = dir.join("held");
    fs::create_dir_all(&folder).expect("the held folder");
    let again = keeps(&folder, &held);
    fs::write(folder.join(format!("{held}.sock")), "").expect("its holder lets go");
    if let Some(mut again) = again {
        // The node runs on this case's polls of the answer. It looks
        // for a file a quarter second after the last look and reads
        // one not whole again for two seconds, so it can't answer
        // inside one wait however long the machine holds this thread;
        // and an end never kept is answered once its patience is
        // spent, which fails the case here.
        loop {
            let early = tokio::time::timeout(Duration::from_millis(600), &mut sprouting).await;
            assert!(
                early.is_err(),
                "no answer comes while no whole end is kept: {early:?}"
            );
            if again() {
                break;
            }
        }
    }
    let sprouted = tokio::time::timeout(Duration::from_secs(20), sprouting)
        .await
        .expect("it answers well before the case's patience is spent");
    let Answer::Err(why) = sprouted else {
        panic!("a sprout whose program ended is refused: {sprouted:?}");
    };
    (held, why)
}

/// What the person's sprout on skiff in `dir` is refused with, where
/// its holder keeps `kept` of its hold: the hold, and the refusal.
async fn refused(dir: &Path, kept: impl FnOnce(&str) -> Outcome) -> (String, String) {
    let skiff = forking_skiff(dir, &[], By::Person);
    refused_by(&skiff, dir, (sprout_on_skiff(dir), PATIENCE), kept).await
}

/// Says the kept end of `held` in `folder` was written at `at`, as its
/// file's own time says it.
fn written_at(folder: &Path, held: &str, at: SystemTime) {
    fs::File::options()
        .write(true)
        .open(outcome::path(folder, held))
        .and_then(|file| file.set_modified(at))
        .expect("the kept end's time is set");
}

/// What the person's sprout on skiff in `dir` is refused with, where
/// its holder keeps its end twice as a holder does: first with one
/// line drawn, as `first` keeps it, a file the node can't take as
/// whole; then with one line more, dated a minute back, so the node
/// takes it as whole the next time it reads. The hold, and the
/// refusal.
async fn refused_kept_twice(dir: &Path, first: impl FnOnce(&Path, &Outcome)) -> (String, String) {
    let skiff = forking_skiff(dir, &[], By::Person);
    let keeps = move |folder: &Path, held: &str| -> Option<Again> {
        let drawn = ended(held, &["pi: reading its settings"]);
        let last = Outcome {
            tail: vec![
                "pi: reading its settings".to_owned(),
                "pi: no key is set".to_owned(),
            ],
            ..drawn.clone()
        };
        first(folder, &drawn);
        let folder = folder.to_owned();
        Some(Box::new(move || {
            outcome::write(&folder, &last).expect("how it ended is kept again");
            written_at(&folder, &last.id, SystemTime::now() - MINUTE);
            true
        }))
    };
    refused_twice(&skiff, dir, (sprout_on_skiff(dir), PATIENCE), keeps).await
}

/// Longer than any wait a node or a holder takes over a kept end.
const MINUTE: Duration = Duration::from_secs(60);

/// What the person's sprout on skiff in `dir` is refused with, where
/// its holder keeps an end that says its hold began `by` milliseconds
/// after the node counted the start. The node counts a start on this
/// case's polls of the answer, after its holder is begun, so the end
/// is kept only once it has: no clock of the case says the instant.
/// The hold, and the refusal.
async fn refused_begun(dir: &Path, by: i64) -> (String, String) {
    let skiff = forking_skiff(dir, &[], By::Person);
    let counts = skiff.clone();
    let keeps = move |folder: &Path, held: &str| -> Option<Again> {
        let (folder, held) = (folder.to_owned(), held.to_owned());
        Some(Box::new(move || {
            let Some(start) = counts.starts.started(&held, &counts.machine) else {
                return false;
            };
            let since = jiff::Timestamp::from_millisecond(start.at + by).expect("an instant");
            let kept = Outcome {
                since: since.to_string(),
                ..ended(&held, &["pi: not found"])
            };
            outcome::write(&folder, &kept).expect("how it ended is kept");
            true
        }))
    };
    refused_twice(&skiff, dir, (sprout_on_skiff(dir), PATIENCE), keeps).await
}

/// How the node says a hold on skiff ended that exited 127, before
/// what its asker can do and the line.
fn exited(held: &str) -> String {
    format!(
        "it started on skiff as {held}, which exited 127 at 2026-12-03T19:00:01Z before a \
         session of it was present"
    )
}

// Of the lines a program drew before it ended, its asker is told the
// last alone, after what they can do, so a reader cut short loses
// only the end of the program's own words.
#[tokio::test]
async fn a_sprout_whose_program_ended_is_told_the_last_line_it_drew_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let drawn = ["pi: reading its settings", "pi: no key is set"];
    let (held, why) = refused(dir.path(), |held| ended(held, &drawn)).await;
    assert_eq!(
        why,
        format!(
            "{}{ELSEWHERE}; its last line: \"pi: no key is set\"",
            exited(&held)
        ),
        "the refusal ends on the last line the program drew, and says no line before it"
    );
}

// A holder cuts each line it keeps at 200 characters, and a file under
// a hold's id may be written by another hand, so the node holds the
// line it tells to that bound itself, counted in characters.
#[tokio::test]
async fn a_last_line_past_a_holders_bound_is_told_cut_at_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let long = "\u{e9}".repeat(outcome::LINE_MOST + 100);
    let (held, why) = refused(dir.path(), |held| ended(held, &[long.as_str()])).await;
    assert_eq!(
        why,
        format!(
            "{}{ELSEWHERE}; its last line: \"{}\"",
            exited(&held),
            "\u{e9}".repeat(outcome::LINE_MOST)
        ),
        "the line told is the first 200 characters of the one kept, and no more"
    );
}

// A line is a program's words, so it is said in quotes with each
// letter that would end the line written as its escape and a quote in
// it escaped, and never runs into the node's own sentence. A letter
// that would turn the line is no part of a kept end as it is read.
#[tokio::test]
async fn a_last_line_is_said_in_quotes_with_what_would_end_it_escaped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let drawn = ["no \"key\"\u{202e}; a sprout asked again\u{2028}begins"];
    let (held, why) = refused(dir.path(), |held| ended(held, &drawn)).await;
    assert_eq!(
        why,
        format!(
            "{}{ELSEWHERE}; its last line: \
             \"no \\\"key\\\"; a sprout asked again\\u{{2028}}begins\"",
            exited(&held)
        ),
        "the line stands in quotes, its quote and its line separator escaped, \
         its turning letter gone"
    );
}

// A key typed in a hold may be echoed in what it drew, so no line of
// one is told, though its file holds one.
#[tokio::test]
async fn a_hold_a_key_was_typed_in_is_told_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (held, why) = refused(dir.path(), |held| Outcome {
        typed: true,
        ..ended(held, &["pi: not found"])
    })
    .await;
    assert_eq!(
        why,
        format!("{}{ELSEWHERE}", exited(&held)),
        "how and when it ended and what its asker can do, and no line"
    );
}

// A program ended as asked said nothing of why it failed, so no line
// of one is told.
#[tokio::test]
async fn a_program_ended_as_asked_is_told_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (held, why) = refused(dir.path(), |held| Outcome {
        asked: true,
        ..ended(held, &["pi: not found"])
    })
    .await;
    assert_eq!(
        why,
        format!(
            "it started on skiff as {held}, which was ended as asked at 2026-12-03T19:00:01Z \
             before a session of it was present{ELSEWHERE}"
        ),
        "how and when it ended and what its asker can do, and no line"
    );
}

// A file that says its hold began before this start was asked is of
// another program under the same id, which its asker never started,
// so no line of it is told. It says one millisecond before the node's
// own count of the start, so nothing else turns its line away.
#[tokio::test]
async fn a_file_of_a_hold_begun_before_the_start_was_asked_is_told_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (held, why) = refused_begun(dir.path(), -1).await;
    assert_eq!(
        why,
        format!("{}{ELSEWHERE}", exited(&held)),
        "how and when it ended and what its asker can do, and no line"
    );
}

// A file that says its hold began the very millisecond the node
// counted the start is that start's, so its line is told.
#[tokio::test]
async fn a_file_of_a_hold_begun_as_the_start_was_counted_is_told_its_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (held, why) = refused_begun(dir.path(), 0).await;
    assert_eq!(
        why,
        format!(
            "{}{ELSEWHERE}; its last line: \"pi: not found\"",
            exited(&held)
        ),
        "the line of a hold begun no earlier than its start was counted is told"
    );
}

// A file that says no instant its hold began can't be held to the
// start, so no line of it is told.
#[tokio::test]
async fn a_file_that_says_no_instant_its_hold_began_is_told_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (held, why) = refused(dir.path(), |held| Outcome {
        since: "lately".to_owned(),
        ..ended(held, &["pi: not found"])
    })
    .await;
    assert_eq!(
        why,
        format!("{}{ELSEWHERE}", exited(&held)),
        "how and when it ended and what its asker can do, and no line"
    );
}

// The line is told only while its start is waited on: a start whose
// patience is spent as its end is read says how and when alone.
#[tokio::test]
async fn a_start_whose_patience_is_spent_is_told_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let asked = (sprout_on_skiff(dir.path()), Duration::ZERO);
    let kept = |held: &str| ended(held, &["pi: not found"]);
    let (held, why) = refused_by(&skiff, dir.path(), asked, kept).await;
    assert_eq!(
        why,
        format!("{}{ELSEWHERE}", exited(&held)),
        "how and when it ended and what its asker can do, and no line"
    );
}

// A program that drew nothing leaves no line to tell, and the node
// says no lead of one.
#[tokio::test]
async fn a_program_that_drew_nothing_is_told_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (held, why) = refused(dir.path(), |held| ended(held, &[])).await;
    assert_eq!(
        why,
        format!("{}{ELSEWHERE}", exited(&held)),
        "how and when it ended and what its asker can do, and no lead of a line"
    );
}

// Under a name, what its asker can do is that the name stays and
// another begins anew, and the line still comes last.
#[tokio::test]
async fn a_named_sprouts_last_line_follows_that_its_name_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let named = Sprout {
        once: Some("01J-tea".to_owned()),
        ..sprout_on_skiff(dir.path())
    };
    let kept = |held: &str| ended(held, &["pi: not found"]);
    let (held, why) = refused_by(&skiff, dir.path(), (named, PATIENCE), kept).await;
    assert_eq!(
        why,
        format!(
            "{}{NAME_STAYS}; its last line: \"pi: not found\"",
            exited(&held)
        ),
        "that its name stays, then the line, and no word of another machine"
    );
}

// The node's log says how and when the program ended, and never the
// line: that is told its asker alone.
#[tokio::test]
async fn the_log_says_how_a_program_ended_and_not_the_line_it_drew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    let log = Arc::new(Mutex::new(Vec::<u8>::new()));
    let kept: Arc<Mutex<Vec<u8>>> = Arc::clone(&log);
    skiff.log = kept;
    let asked = (sprout_on_skiff(dir.path()), PATIENCE);
    let kept = |held: &str| ended(held, &["pi: not found"]);
    let (held, _why) = refused_by(&skiff, dir.path(), asked, kept).await;
    let logged = String::from_utf8(log.lock().expect("the log").clone()).expect("words");
    let proved: Vec<&str> = logged
        .lines()
        .filter(|line| line.contains("before a session of it was present"))
        .collect();
    assert_eq!(
        proved.len(),
        1,
        "one line of the log says how the proof ended: {logged}"
    );
    assert!(
        logged.contains(&format!("{}\n", exited(&held))),
        "that line ends on how and when the program ended: {logged}"
    );
    assert!(
        !logged.contains("pi: not found"),
        "the log says no word the program drew: {logged}"
    );
}

// A holder keeps its end before it has read its program's last output
// and says so, so the line told is the last of the file it keeps once
// it has, and never the last of the first. The first file is dated a
// minute back, so its key alone keeps the node from taking it.
#[tokio::test]
async fn an_end_kept_unread_is_read_again_and_its_later_line_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let unread = |folder: &Path, first: &Outcome| {
        outcome::write_unread(folder, first).expect("how it ended is first kept, unread");
        written_at(folder, &first.id, SystemTime::now() - MINUTE);
    };
    let (held, why) = refused_kept_twice(dir.path(), unread).await;
    assert_eq!(
        why,
        format!(
            "{}{ELSEWHERE}; its last line: \"pi: no key is set\"",
            exited(&held)
        ),
        "the line told is the last of the file kept once the last output was read"
    );
}

// A holder from before the key keeps its end twice and says neither
// apart, so a file that says nothing is read again until its holder's
// wait is over, and the line told is the last of what is then kept.
// The first file is dated an hour ahead, so it says no key and is
// never old enough however long this case is held.
#[tokio::test]
async fn an_end_kept_a_moment_ago_saying_nothing_is_read_again_and_its_later_line_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let young = |folder: &Path, first: &Outcome| {
        outcome::write(folder, first).expect("how it ended is first kept");
        written_at(folder, &first.id, SystemTime::now() + 60 * MINUTE);
    };
    let (held, why) = refused_kept_twice(dir.path(), young).await;
    assert_eq!(
        why,
        format!(
            "{}{ELSEWHERE}; its last line: \"pi: no key is set\"",
            exited(&held)
        ),
        "the line told is the last of the file as it stood once its holder's wait was over"
    );
}

// A holder killed between its two writes leaves its end unread for
// good, and a tail that may be short is never told as the last line.
#[tokio::test]
async fn an_end_left_unread_for_good_is_told_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let asked = (sprout_on_skiff(dir.path()), PATIENCE);
    let keeps = |folder: &Path, held: &str| {
        let first = ended(held, &["pi: reading its settings"]);
        outcome::write_unread(folder, &first).expect("how it ended is kept, unread");
    };
    let (held, why) = refused_as(&skiff, dir.path(), asked, keeps).await;
    assert_eq!(
        why,
        format!("{}{ELSEWHERE}", exited(&held)),
        "how and when it ended and what its asker can do, and no line"
    );
}

// The key says unread only as `true`: a file that says it any other
// way is whole, as one that says nothing is.
#[tokio::test]
async fn an_end_that_says_unread_as_no_true_is_whole_and_its_line_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let asked = (sprout_on_skiff(dir.path()), PATIENCE);
    let keeps = |folder: &Path, held: &str| {
        outcome::write_unread(folder, &ended(held, &["pi: not found"])).expect("it is kept");
        let kept = outcome::path(folder, held);
        let said = fs::read_to_string(&kept).expect("the kept end");
        assert!(
            said.contains("\"unread\":true"),
            "kept saying unread: {said}"
        );
        fs::write(
            &kept,
            said.replace("\"unread\":true", "\"unread\":\"soon\""),
        )
        .expect("the kept end, saying it otherwise");
    };
    let (held, why) = refused_as(&skiff, dir.path(), asked, keeps).await;
    assert_eq!(
        why,
        format!(
            "{}{ELSEWHERE}; its last line: \"pi: not found\"",
            exited(&held)
        ),
        "a file that says unread as no true is whole, so its last line is told"
    );
}
