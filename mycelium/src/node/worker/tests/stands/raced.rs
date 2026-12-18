//! What a worker's node owes a session ([`super::rouse`]) where two of its
//! own threads, or two of its own starts, meet: a judgement of the sessions
//! and a look at what is owed, a line its store held as it started and a
//! session that ran across that start, and a look that can't list the
//! folder of holds.
//!
//! Round council-20261207T000350730-000073 found each by reading:
//! no test before these ran a look beside a judgement, started a
//! node again with a seat that ran, or shut the folder of holds.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::super::own_uid;
use super::connects;
use super::kept::{rests, said_as};
use super::rouse::{hold_of, kept, lands, line, looked, parked_worker_machine, woken_for};
use super::roused::{node_again, sent};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

/// Whether another thread holds the sessions of `shared` for fifty
/// milliseconds on end, within two seconds: one that waits while it
/// holds them, not one that passes through.
fn sessions_stay_held(shared: &Shared<Memory>) -> bool {
    let mut held = 0;
    for _ in 0..1_000 {
        held = match shared.inner.try_lock() {
            Err(std::sync::TryLockError::WouldBlock) => held + 1,
            _ => 0,
        };
        if held == 25 {
            return true;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    false
}

// F1, F8: a judgement set its sessions, let them go, and only then
// said whether it read every presence; a look took that word first
// and read the sessions after. So a look could pair the word of the
// last whole judgement with the sessions a short one had just set,
// read a seat the short reading left out as gone, and drop what it
// was owed. Each now holds the sessions across both, so the word a
// look goes by is that of the judgement whose sessions it reads.
#[tokio::test]
async fn a_look_goes_by_the_word_of_the_judgement_whose_sessions_it_reads() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;

    let word = shared.rousing.hold_judged();
    let judging = std::thread::spawn({
        let shared = shared.clone();
        move || shared.read_sessions()
    });
    assert!(
        sessions_stay_held(&shared),
        "a judgement lets go of the sessions it set before it has said its word"
    );
    drop(word);
    judging.join().expect("the judgement ends");

    let word = shared.rousing.hold_judged();
    let looking = std::thread::spawn({
        let shared = shared.clone();
        move || shared.rouse(tokio::time::Instant::now())
    });
    assert!(
        sessions_stay_held(&shared),
        "a look takes a judgement's word before it holds the sessions it reads"
    );
    drop(word);
    looking.join().expect("the look ends");
}

/// Whether session 05f6, which ran across its node's start, is
/// woken for a line it can't have taken, where it parks as soon as
/// it presents to the node started after. The line is one the store
/// held as that node started, or one that lands `live` milliseconds
/// after it started, a judgement of the sessions following it. The
/// session presents `later` milliseconds on, a judgement of the sessions
/// ending just before it where `judged`.
async fn woken_across_a_start(live: Option<u64>, later: u64, judged: bool) -> bool {
    woken_across_a_start_read_for(0, live, later, judged).await
}

/// As [`woken_across_a_start`], where the node started after takes
/// `reading` milliseconds to read its store, once it has judged its
/// sessions.
async fn woken_across_a_start_read_for(
    reading: u64,
    live: Option<u64>,
    later: u64,
    judged: bool,
) -> bool {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holdings) = parked_worker_machine(dir.path()).await;
    let (hold, wake, _) = hold_of(&shared);
    // The session is woken and runs on, so its node settles a line and
    // keeps a floor beside its holds.
    let first = lands(&shared, &sent(3_000, &["@3WRKR5"])).await;
    assert_eq!(woken_for(&wake), Some(first));
    fs::remove_file(&wake).expect("the wake is taken");
    rests(&hold, false);
    let session = connects(&shared, &holdings, Some(500));
    said_as(&session, "listening").expect("it is present, idle");
    shared.read_sessions();

    // Its node ends. The node started after judges its sessions and
    // reads its store, which holds the line where it landed while
    // none ran.
    let apart = tempfile::tempdir().expect("a temporary folder");
    let (again, holdings) = node_again(apart.path(), &shared);
    let asked = sent(1_000, &["@3WRKR5"]);
    let before = live.is_none().then(|| kept(&again, &asked));
    again.read_sessions();
    tokio::time::advance(Duration::from_millis(reading)).await;
    again.read_messages();
    looked(&again).await;
    let missed = match (before, live) {
        (Some(missed), _) => missed,
        (None, after) => {
            let after = Duration::from_millis(after.unwrap_or_default());
            // Slept through on the paused clock, which steps from
            // timer to timer, so the look this node armed for what
            // the node before left is made at its own time, before
            // the line lands. A jump of the clock only wakes that
            // look, and it is then made ahead of the judgement
            // below only where the line's own look, on a thread of
            // its own, still runs as this thread first waits on it.
            tokio::time::sleep(after).await;
            let missed = lands(&again, &asked).await;
            again.read_sessions();
            missed
        }
    };
    tokio::time::advance(Duration::from_millis(later)).await;
    if judged {
        again.read_sessions();
    }
    let session = connects(&again, &holdings, Some(500));
    said_as(&session, "listening").expect("it is present again, idle");
    again.read_sessions();
    assert!(!wake.exists(), "a seat that runs is woken");

    // It parks at once, before it can have taken the line.
    said_as(&session, "parked").expect("it is present, parked");
    rests(&hold, true);
    session.leave();
    looked(&again).await;
    let woken = woken_for(&wake);
    assert!(
        woken.as_ref().is_none_or(|line| *line == missed),
        "it is woken for the line it missed and no other: {woken:?}"
    );
    woken.is_some()
}

// F22: a seat's presence is its node's process's, so a seat that
// runs across its node's start reads as ended until it presents to
// the node started after. A line that landed while no node ran was
// judged against no seat as that node read its store, and let go at
// its next judgement of the sessions, a moment before the seat came
// back: the seat then parked without it and slept on its question.
// A line read as a node starts stays to be judged for five minutes
// after, and is owed a seat from when the seat is first read, since
// that is when its harness can first have heard it.
#[tokio::test(start_paused = true)]
async fn a_line_read_as_a_node_starts_is_owed_a_session_that_ran_across_the_start() {
    for (later, woken) in [(299_999, true), (300_000, false)] {
        assert_eq!(
            woken_across_a_start(None, later, true).await,
            woken,
            "a seat that presents {later} ms after its node read the line"
        );
    }
}

// Round council-20261207T015113089-000078 (F2, F10): the five
// minutes ran from a node's first look, which judges its sessions
// before it reads its store, and no session's link is taken until
// that is read. A store read for minutes, as the busiest machine's
// is, so used them up before a seat could present. They run from
// when the store's lines are read.
#[tokio::test(start_paused = true)]
async fn a_nodes_first_minutes_run_from_when_it_has_read_its_store() {
    for (later, woken) in [(299_999, true), (300_000, false)] {
        assert_eq!(
            woken_across_a_start_read_for(200_000, None, later, true).await,
            woken,
            "a seat that presents {later} ms after its node read its store, which \
             took it 200 seconds"
        );
    }
}

/// A node made again on the machine of session 05f6 after its node ended,
/// the session having run across that, with its hold's record: the node
/// before woke the session for a line and settled it, so it left a floor
/// beside its holds. The node made again has neither judged its sessions
/// nor read its store.
async fn ran_across_a_start(dir: &Path, apart: &Path) -> (Again, PathBuf) {
    let (shared, holdings) = parked_worker_machine(dir).await;
    let (hold, wake, _) = hold_of(&shared);
    let first = lands(&shared, &sent(3_000, &["@3WRKR5"])).await;
    assert_eq!(woken_for(&wake), Some(first));
    fs::remove_file(&wake).expect("the wake is taken");
    rests(&hold, false);
    let session = connects(&shared, &holdings, Some(500));
    said_as(&session, "listening").expect("it is present, idle");
    shared.read_sessions();
    let (again, holdings) = node_again(apart, &shared);
    (Again(again, holdings), hold)
}

/// A node made again ([`node_again`]) with the connections it
/// holds, read as that node wherever one is asked for.
struct Again(Shared<Memory>, Holdings);

impl std::ops::Deref for Again {
    type Target = Shared<Memory>;

    fn deref(&self) -> &Shared<Memory> {
        &self.0
    }
}

/// The line session 05f6 is woken for where it presents to `again`
/// and parks at once, before it can have taken any, the look that
/// asks ended.
async fn woken_as_it_parks(again: &Again, hold: &Path) -> Option<String> {
    let session = connects(again, &again.1, Some(500));
    said_as(&session, "listening").expect("it is present again, idle");
    again.read_sessions();
    said_as(&session, "parked").expect("it is present, parked");
    rests(hold, true);
    session.leave();
    looked(again).await;
    woken_for(&hold.with_extension("wake"))
}

/// Whether session 05f6, which ran across its node's start, is
/// woken for a line that lands on the node started after, its id
/// saying it was sent `stamped` milliseconds before now, behind 256
/// lines for a session that isn't here. The first of those says it was sent
/// `others` milliseconds before now and each after it `step` more; they are
/// read from the store as that node starts where `stored`, and land one by
/// one after it started where not.
///
/// Round council-20261207T035951752-000089 (F14): a test's line is
/// named by its stamp alone, and the store refuses a second of one
/// name, so no ladder here steps back from now by whole seconds:
/// the line the seat was first woken for is stamped three seconds
/// before an earlier now. Each ladder climbs, and stays within
/// those three seconds or ahead of now.
async fn woken_for_the_last_to_land(
    stamped: i64,
    (others, step): (i64, i64),
    stored: bool,
) -> bool {
    let (dir, apart) = (tempfile::tempdir(), tempfile::tempdir());
    let (dir, apart) = (dir.expect("a folder"), apart.expect("a folder"));
    let (again, hold) = ran_across_a_start(dir.path(), apart.path()).await;
    again.read_sessions();
    let full = (0..256).map(|n| sent(others + n * step, &["@9WRKR9"]));
    let full: Vec<_> = full.collect();
    if stored {
        for line in &full {
            kept(&again, line);
        }
    }
    again.read_messages();
    looked(&again).await;
    if !stored {
        for line in &full {
            lands(&again, line).await;
        }
    }
    let missed = lands(&again, &sent(stamped, &["@3WRKR5"])).await;
    let woken = woken_as_it_parks(&again, &hold).await;
    assert!(
        woken.as_ref().is_none_or(|line| *line == missed),
        "it is woken for the line that landed last and no other: {woken:?}"
    );
    woken.is_some()
}

// Round council-20261207T030013611-000084 (F1, F5, F9, F12): what
// was let go over the 256 kept was chosen by when each line's id
// says it was sent, a stamp its sender chose. So a line long on its
// way, or from a sender whose clock runs slow, went in the very
// look it landed in where 256 others waited, and 256 lines stamped
// ahead of the node's clock held their places against every line
// that landed after them. The node goes by when each reached its
// room, by its own clock: the moment a line landed, and for one its
// store held as it started the time its id says, where that is
// before the read.
#[tokio::test(start_paused = true)]
async fn the_lines_let_go_over_the_most_kept_are_the_first_to_reach_the_worker_machine() {
    for (stamped, others, stored, what) in [
        (300_000, (2_900, -1), false, "stamped before all it held"),
        (1_000, (-1_000, -1_000), false, "behind 256 stamped ahead"),
        (
            1_000,
            (-30_000, -100),
            true,
            "behind 256 its store held, stamped ahead",
        ),
    ] {
        assert!(
            woken_for_the_last_to_land(stamped, others, stored).await,
            "the last line to land, {what}, was let go"
        );
    }
}

// Round council-20261207T004705505-000074 (F1): only a line the
// node read from its store as it started stayed to be judged. One
// that landed after, while the seat that ran across the start still
// read as ended, was let go at the next judgement of the sessions
// as any line is, and the seat slept on it all the same. Every line
// that lands within five minutes of a node reading its store stays to
// the end of those five minutes, and no longer: one that lands as
// they end is a line as any other. By then a session whose hold
// still runs with nothing presenting is one its node took up and
// reads as running (`unsaid/before.rs`), so such a line is owed it
// from its landing, as any line a running session parks before
// taking.
#[tokio::test(start_paused = true)]
async fn a_line_that_lands_soon_after_a_node_starts_is_owed_a_session_that_ran_across_the_start() {
    for (live, later, woken) in [
        (0, 299_999, true),
        (299_998, 1, true),
        (0, 300_000, false),
        (300_000, 0, true),
    ] {
        assert_eq!(
            woken_across_a_start(Some(live), later, true).await,
            woken,
            "a line that lands {live} ms after its node started, and a seat that \
             presents {later} ms after that"
        );
    }
}

// Round council-20261207T004705505-000074 (F2, F9, F21): the five
// minutes held only where a judgement of the sessions ended between
// them and the seat presenting, since a look owed the line before
// it let it go. On a room that quiet a seat that presented an hour
// after its node started was owed the line as from then. Past the
// five minutes a line kept for them is a line as any other: owed
// from when it landed, so a seat read running long after holds it
// as taken. And owed all the same (council 000078, F9): a seat that
// presents twenty milliseconds after a line that landed as the five
// minutes ended is woken for it, as for any line.
#[tokio::test(start_paused = true)]
async fn a_line_kept_as_a_node_starts_is_a_line_as_any_other_five_minutes_on() {
    for (live, later, woken) in [
        (None, 299_999, true),
        (None, 300_000, false),
        (None, 3_600_000, false),
        (Some(0), 300_000, false),
        (Some(299_990), 20, true),
    ] {
        assert_eq!(
            woken_across_a_start(live, later, false).await,
            woken,
            "a seat that presents {later} ms on, no judgement of the sessions \
             between: {live:?}"
        );
    }
}

// F23: a look that couldn't list the folder of holds read every
// hold as parked no more, so it forgot each seat it had woken and
// was waiting on, and the next line for one wrote a second wake: a
// start for nothing once the seat next parked. A folder that can't
// be listed says nothing of its holds, as it ends none.
#[tokio::test]
async fn a_look_that_cant_list_its_holds_forgets_no_session_being_started() {
    assert_ne!(
        woken_again_past(0o300).await,
        Some(true),
        "a session being started is woken again after a look that listed no holds"
    );
}

// A folder of holds that lists and can't be searched opens no
// record, so each hold read as parked no more there too, and the
// session being started was forgotten the same way.
#[tokio::test]
async fn a_look_that_cant_search_its_holds_forgets_no_session_being_started() {
    assert_ne!(
        woken_again_past(0o400).await,
        Some(true),
        "a session being started is woken again after a look that opened no hold"
    );
}

/// Whether a session woken once, its holder waiting its turn to
/// start it, is woken again by the line after a look made while the
/// folder of holds is of `mode`: none for an account that is refused
/// nothing, which reads a folder of any mode.
async fn woken_again_past(mode: u32) -> Option<bool> {
    if own_uid() == 0 {
        return None;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let open = |mode| {
        fs::set_permissions(&shared.held, fs::Permissions::from_mode(mode))
            .expect("the folder of holds is set");
    };
    let first = lands(&shared, &line(1, "@3WRKR5", "question")).await;
    assert_eq!(woken_for(&wake), Some(first));
    // Its holder takes the wake and waits its turn to start it.
    fs::remove_file(&wake).expect("the wake is taken");
    open(mode);
    lands(&shared, &line(2, "@3WRKR5", "question")).await;
    open(0o700);
    lands(&shared, &line(3, "@3WRKR5", "question")).await;
    Some(wake.exists())
}

// The lines a node's store held as it started were in its machine before
// one that landed while it read them, though that read brings them in
// behind it: where they fill the 256 kept, it is one of them that goes, and
// the line that landed stays for its session.
#[tokio::test(start_paused = true)]
async fn a_line_that_lands_as_a_node_reads_its_store_outlasts_those_the_store_held() {
    let (dir, apart) = (tempfile::tempdir(), tempfile::tempdir());
    let (dir, apart) = (dir.expect("a folder"), apart.expect("a folder"));
    let (again, hold) = ran_across_a_start(dir.path(), apart.path()).await;
    again.read_sessions();
    for earlier in 1..=256 {
        kept(&again, &sent(2_900 - earlier, &["@9WRKR9"]));
    }
    let missed = lands(&again, &sent(1_000, &["@3WRKR5"])).await;
    again.read_messages();
    looked(&again).await;
    assert_eq!(
        woken_as_it_parks(&again, &hold).await,
        Some(missed),
        "a line that landed as the store was read was let go for landing first"
    );
}

// Round council-20261207T035951752-000089 (F1, F8, F16, F21): a
// line read from the store was held to have reached the room no
// later than the END of that read, which on a full store takes
// minutes, while lines land. So 256 lines the store held, each
// stamped ahead of the node's clock, outlasted a line that landed
// while they were read, though every one of them was in the room
// before it. A line the store held as its node started reached the
// room before any line that node saw land, whatever its id says.
#[tokio::test(start_paused = true)]
async fn a_line_that_lands_as_a_node_reads_its_store_outlasts_those_stamped_ahead() {
    let (dir, apart) = (tempfile::tempdir(), tempfile::tempdir());
    let (dir, apart) = (dir.expect("a folder"), apart.expect("a folder"));
    let (again, hold) = ran_across_a_start(dir.path(), apart.path()).await;
    again.read_sessions();
    for ahead in 0..256 {
        kept(&again, &sent(-30_000 - ahead * 100, &["@9WRKR9"]));
    }
    let missed = lands(&again, &sent(1_000, &["@3WRKR5"])).await;
    again.read_messages();
    looked(&again).await;
    assert_eq!(
        woken_as_it_parks(&again, &hold).await,
        Some(missed),
        "a line that landed as the store was read was let go for 256 it held, stamped ahead"
    );
}

// Round council-20261207T035951752-000089 (F2, F9, F17, F22): a
// line the watch of a running node lost, found when it next read
// its store whole, was held to have reached the room when its id
// says it was sent. So one long on its way, or from a sender whose
// clock runs slow, was the first let go where 256 others waited,
// though it reached the room after every one of them. It landed
// while this node ran, so it reached the room no earlier than the
// node learned of it: at that read.
#[tokio::test(start_paused = true)]
async fn a_line_a_running_nodes_watch_lost_is_as_new_as_the_read_that_found_it() {
    let (dir, apart) = (tempfile::tempdir(), tempfile::tempdir());
    let (dir, apart) = (dir.expect("a folder"), apart.expect("a folder"));
    let (again, hold) = ran_across_a_start(dir.path(), apart.path()).await;
    again.read_sessions();
    again.read_messages();
    looked(&again).await;
    for landed in 0..256 {
        lands(&again, &sent(2_900 - landed, &["@9WRKR9"])).await;
    }
    // Its watch lost this one, sent eleven minutes back: the store
    // holds it, and the node reads it only as it reads them all.
    let lost = kept(&again, &sent(660_000, &["@3WRKR5"]));
    again.read_messages();
    looked(&again).await;
    assert_eq!(
        woken_as_it_parks(&again, &hold).await,
        Some(lost),
        "a line the watch lost was let go for when its id says it was sent"
    );
}

// Round council-20261207T035951752-000089 (F10): the rule for lines
// that land while a node runs, stated. What goes over the 256 kept
// is the first to land, whatever each id says: a stamp is its
// sender's word, and a room keeps to its own clock. So a line that
// lands for a seat yet to present is the one let go where 256 land
// after it, though each of them says it was sent before it, as the
// lines a link brings in after a long parting do.
#[tokio::test(start_paused = true)]
async fn a_line_that_lands_before_256_others_goes_though_each_says_it_was_sent_first() {
    let (dir, apart) = (tempfile::tempdir(), tempfile::tempdir());
    let (dir, apart) = (dir.expect("a folder"), apart.expect("a folder"));
    let (again, hold) = ran_across_a_start(dir.path(), apart.path()).await;
    again.read_sessions();
    again.read_messages();
    looked(&again).await;
    // Stamped ahead of this node's clock, so each after it says it
    // was sent before it however long they take to land.
    lands(&again, &sent(-50_000, &["@3WRKR5"])).await;
    for landed in 0..256 {
        lands(&again, &sent(2_900 - landed, &["@9WRKR9"])).await;
    }
    assert_eq!(
        woken_as_it_parks(&again, &hold).await,
        None,
        "the first line to land outlasted 256 that landed after it"
    );
}
