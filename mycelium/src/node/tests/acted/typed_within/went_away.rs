//! An act held to the person's line (`typed_within_s`) on a machine
//! whose node is told the file that says whether the person is at
//! it: the seconds a line opens end early as they go away.
//!
//! Such an act does something before the person, and an empty desk
//! is no desk they sit at. So while the file says `away`, a line
//! the node saw no later than the file was last written lets
//! nothing run, the line that sent them away among them, and
//! nothing is kept to run at their return: its asker says so in its
//! reply. The mark only narrows. A file that says `here`, one that
//! isn't there and one that holds another word leave the act held
//! by its seconds alone, a line the person writes after the away
//! word is newer than the word and lets its session ask, and the
//! person asking at the machine itself is held to no mark.

use std::time::SystemTime;

use super::*;

/// How the refusal for the person having gone away ends: what its
/// asker does now, and when to ask again.
const ENDS: &str = "Nothing is run, now or at their return: say so in your reply, and ask \
                    again once they write to 4UHC5Q from there";

/// Skiff as [`skiff_that_dialled`] makes it under a folder of its
/// own, kept beside it, declaring [`ACT`] for a session the person
/// wrote to in the last half hour and told a file there, not yet
/// written, that says whether the person is at it.
fn skiff_told_a_mark() -> (tempfile::TempDir, Shared<Memory>) {
    let kept = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(kept.path()).expect("its whole path");
    let mut skiff = skiff_that_dialled(&dir);
    declares_within(&skiff, 1800);
    skiff.here_mark = Some(dir.join("here-mark"));
    (kept, skiff)
}

/// Has the file `skiff` is told of hold `word`, last written at
/// `written`: the time is set and not left to the file system,
/// whose own lags the clock a line is timed by.
fn marks(skiff: &Shared<Memory>, word: &str, written: SystemTime) {
    let file = skiff.here_mark.as_deref().expect("skiff is told a file");
    fs::write(file, word).expect("the word is written");
    let opened = (fs::File::options().write(true).open(file)).expect("the file opens");
    opened.set_modified(written).expect("its time is set");
}

// The person writes to a session and goes away: their harness lays
// the away word after the line, as it does for the very line that
// says they are leaving. An act that session then asks would open
// something before an empty desk, so it is refused, machine first,
// saying how long ago they went, that nothing is kept for their
// return and what the session does: say so, and ask again once they
// write. It holds under 240 characters at a machine's longest name,
// a long act's and a week's seconds. The log keeps it once and the
// record of runs nothing.
#[tokio::test]
async fn an_act_held_to_the_persons_line_is_refused_once_they_went_away_after_that_line() {
    let (_kept, skiff) = skiff_told_a_mark();
    person_writes_to(&skiff, ASKER).await;
    marks(&skiff, "away\n", SystemTime::now());
    let before = crate::lines::said().len();
    let why = refused(&skiff, act_from(WORKER, "skiff")).await;
    let opens = format!("skiff runs {ACT} only while the person is at it: they went away ");
    let ago = why
        .strip_prefix(opens.as_str())
        .and_then(|rest| rest.strip_suffix(format!(" s ago. {ENDS}").as_str()));
    assert!(
        ago.is_some_and(|ago| ago.parse::<u64>().is_ok_and(|ago| ago < 30)),
        "wanted it to say how many seconds ago they went away, and end on what its asker \
         does: {why}"
    );
    let longest = why.len() - "skiff".len() - ACT.len() - ago.map_or(0, str::len) + 34 + 24 + 7;
    assert!(
        longest < 240,
        "wanted it under 240 characters at a 34-letter machine, a 24-letter act and seven \
         digits of seconds: {longest}"
    );
    let logged = format!("a run is refused: {why}");
    let said = crate::lines::said();
    let times = said[before..].iter().filter(|line| **line == logged);
    assert_eq!(
        times.count(),
        1,
        "the log keeps it once, as its asker heard it"
    );
    assert!(
        !skiff.runs.journal.exists(),
        "and the record of runs keeps nothing of it, so nothing runs at their return"
    );
}

// The away word stands for the whole machine, and the person may
// write to one session while it still says away: their harness ends
// away in that session alone. A line the node saw after the word
// was laid is newer proof than the word, so the session it was
// written to is let, as a desk they are typing at is no empty desk.
#[tokio::test]
async fn a_line_the_person_writes_after_they_went_away_lets_its_session_ask() {
    let (_kept, skiff) = skiff_told_a_mark();
    let an_hour_ago = SystemTime::now() - Duration::from_secs(3600);
    marks(&skiff, "away\n", an_hour_ago);
    person_writes_to(&skiff, ASKER).await;
    runs_for(
        &skiff,
        act_from(WORKER, "skiff"),
        "the act run for a session the person wrote to after the away word",
    )
    .await;
}

// The mark only narrows: nothing it says, and nothing it fails to
// say, lets more than the row's seconds do or refuses a session
// the person wrote to while they are not said away. A harness from
// before the file writes none, and a file a moment from its word
// reads empty, so a node that refused for those would switch every
// such act off with nothing its asker could do.
#[tokio::test]
async fn a_mark_that_says_here_or_no_word_leaves_an_act_held_by_its_seconds_alone() {
    let (_kept, skiff) = skiff_told_a_mark();
    person_writes_to(&skiff, ASKER).await;
    let asked = || act_from(WORKER, "skiff");
    runs_for(&skiff, asked(), "the act run where the file isn't there").await;
    for word in ["here\n", "", "out to lunch", "away from the desk"] {
        marks(&skiff, word, SystemTime::now());
        let of = format!("the act run where the file holds «{word}»");
        runs_for(&skiff, asked(), &of).await;
    }
    let file = skiff.here_mark.clone().expect("skiff is told a file");
    fs::remove_file(&file).expect("the file goes");
    fs::create_dir(&file).expect("a folder is laid in its place");
    runs_for(&skiff, asked(), "the act run where a folder lies there").await;
}

// The person asking at the machine itself is no session and is held
// to no line, so no mark holds them either: they are at it as they
// ask, whatever a file says.
#[tokio::test]
async fn the_person_asking_at_their_own_machine_is_held_to_no_mark() {
    let (_kept, skiff) = skiff_told_a_mark();
    marks(&skiff, "away\n", SystemTime::now());
    runs_for(
        &skiff,
        act_as_a_run(ACT, "skiff"),
        "the act run for the person, whom the file says is away",
    )
    .await;
}
