//! The tests of the word that nobody attends a session as the
//! person carries it from a machine where a person works, asked by
//! the person's own login at that machine's node: there each
//! session runs in a hold of its own, its node launches none and
//! keeps no record of seats, and the session writes its own
//! presence.

use super::super::starter_said::above_harbours_pi;
use super::*;

/// The other hold a desk holds, parked, its session gone, which the
/// book names no start of.
const OTHER: &str = "5e552022";

/// A desk's node under `dir`, skiff easing itself where a person
/// works, and what lets its holds' stand-ins go: its one session
/// runs in the hold [`HELD`], whose program is that session's own
/// pi, as of a session started held, beside [`OTHER`]. Its presence
/// says `says` too, given the folder its holds are kept in, and by
/// that its node sees it in the hold `seen`.
async fn a_desk(
    dir: &Path,
    says: fn(&Path) -> Value,
    seen: Option<&str>,
) -> (Shared<Memory>, LetGo) {
    let socket = dir.join("work.sock");
    let held = held_of(&socket);
    let (holder, sleeps) = holds_for_real(&held, HELD);
    let (other, others) = holds_for_real(&held, OTHER);
    let let_go = LetGo(vec![holder, sleeps, other, others]);
    records(&held, HELD, Some(P7003.cast_unsigned()));
    records(&held, OTHER, None);
    let desk = easing_skiff_with(&socket, &["remote"], &says(&held), &harbour_quests()).await;
    let session = listed(&desk, "s-harbour");
    assert_eq!(
        session.held.as_deref(),
        seen,
        "the hold its presence leads its node to: {:?}",
        session.presence
    );
    (desk, let_go)
}

/// The line `desk`, under `dir`, keeps of the person's carry of its
/// one session to tern, asked by the person's own login.
async fn persons_carry_kept(dir: &Path, desk: &Shared<Memory>) -> Value {
    let socket = dir.join("work.sock");
    asks_as_the_person(&socket);
    let mut asked = desk.clone();
    asked.client = Some(std::process::id().cast_signed());
    let steer = Request::Steer {
        address: "harbor".to_owned(),
        steer: json!({"act": "carry", "to": "tern", "from": "person"}),
        proven: false,
    };
    let told = answered(&asked, Ok(steer)).await;
    assert!(
        matches!(&told, Answer::Ok(Response::Steered { .. })),
        "its session is told the person's carry: {told:?}"
    );
    let line = carry_kept(&socket);
    assert_eq!(
        line["by"],
        json!("person"),
        "the one line its node kept is the person's carry's: {line}"
    );
    line
}

/// What a session that names its own hold says besides: nothing.
fn nothing_more(_held: &Path) -> Value {
    json!({})
}

// The lead's row of 12 December 2026: the person's carry was held
// through a room's node told by its maker's link's end, and nowhere
// as the person's own login asks it of a node where a person works.
// There the line of the person's carry keeps the word where the
// book keeps the start of the session's hold as one nobody attends.
#[tokio::test]
async fn a_desks_session_the_person_carries_keeps_that_nobody_attends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    booked_here(&desk, &asked_just_now(true));
    let line = Box::pin(persons_carry_kept(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "the line of the person's carry, asked at a desk of a session whose hold nobody \
         attends, keeps that nobody attends it: {line}"
    );
}

// And where somebody attends that hold the line says nothing of who
// attends the session.
#[tokio::test]
async fn a_desks_session_the_person_carries_keeps_no_word_where_somebody_attends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    booked_here(&desk, &asked_just_now(false));
    let line = Box::pin(persons_carry_kept(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        None,
        "the line of the person's carry, asked at a desk of a session whose hold somebody \
         attends, says nothing of who attends it: {line}"
    );
}

/// The environment of a process as the kernel never tells it: the
/// pipe laid where it was told, and the hold on that pipe that
/// keeps the look that came to read it waiting.
struct NeverTold {
    at: PathBuf,
    _held: fs::File,
}

impl Drop for NeverTold {
    // The pipe's name goes before its hold does. A look that first
    // reaches the pipe once its hold is gone opens a pipe nobody
    // holds, and such an open waits for as long as nobody does: its
    // thread would never end, nor a runtime that waits for it. With
    // the name gone first, an open that finds the pipe finds it
    // held, and every later one finds no file.
    fn drop(&mut self) {
        let gone = fs::remove_file(&self.at);
        if !std::thread::panicking() {
            gone.expect("the pipe's name is taken away before its hold is let go");
        }
    }
}

/// How long a look at a process is given to come to its read: long,
/// so a machine kept busy fails no look that would come.
const LOOKS_WITHIN: Duration = Duration::from_secs(30);

/// Lays a pipe, held by nothing, where the kernel's stand-in beside
/// `socket` tells the environment of s-harbour's pi, which a look at
/// that process reads, and answers where it lies: a look that comes
/// to open it waits there until [`held_under_a_look`] finds it.
fn environment_laid_as_a_pipe(socket: &Path) -> PathBuf {
    let at = procs_of(socket).join(P7003.to_string()).join("environ");
    fs::remove_file(&at).expect("the file it was told by is taken away");
    let made = std::process::Command::new("mkfifo")
        .arg(&at)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "mkfifo made no pipe: {made}");
    at
}

/// The hold on the pipe `at` once a look has come to read it: an
/// open to write that waits on nothing fails for as long as nothing
/// has the pipe open to read, so the one that opens proves a look is
/// at its read, which then waits for as long as what this answers
/// is kept. It is tried, this task giving way between tries so the
/// carry that begins the look runs, within [`LOOKS_WITHIN`] by the
/// machine's own clock, the node's being held still. Where no look
/// came, the pipe's name is taken away with both its ends held, so
/// one that comes later finds no file, and the case fails saying so.
async fn held_under_a_look(at: PathBuf) -> NeverTold {
    use rustix::fs::{Mode, OFlags};
    let ends = std::time::Instant::now() + LOOKS_WITHIN;
    loop {
        let flags = OFlags::WRONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
        if let Ok(held) = rustix::fs::open(&at, flags, Mode::empty()) {
            let held = fs::File::from(held);
            return NeverTold { at, _held: held };
        }
        if std::time::Instant::now() >= ends {
            let both = fs::OpenOptions::new().read(true).write(true).open(&at);
            drop(both.map(|held| NeverTold { at, _held: held }));
            panic!(
                "no look at the session's process came to read its environment within {} s \
                 of the carry being asked",
                LOOKS_WITHIN.as_secs()
            );
        }
        tokio::task::yield_now().await;
    }
}

/// The line `desk`, under `dir`, keeps of the person's carry of its
/// one session, as [`persons_carry_kept`] asks it, where a look at
/// that session's process is never answered: once that look is at
/// its read, the carry is given longer than any such look is waited
/// for, a round at a time, until it is done.
async fn carried_past_a_look(dir: &Path, desk: &Shared<Memory>) -> Value {
    let at = environment_laid_as_a_pipe(&dir.join("work.sock"));
    tokio::time::pause();
    let carrying = tokio::spawn({
        let (dir, desk) = (dir.to_owned(), desk.clone());
        async move { persons_carry_kept(&dir, &desk).await }
    });
    let never = held_under_a_look(at).await;
    for _ in 0..8 {
        if carrying.is_finished() {
            break;
        }
        tokio::time::advance(Duration::from_secs(6)).await;
        for _ in 0..32 {
            tokio::task::yield_now().await;
        }
    }
    tokio::time::resume();
    let line = tokio::time::timeout(PATIENCE, carrying)
        .await
        .expect("the person's carry goes on where no look at its session is answered")
        .expect("it runs whole");
    drop(never);
    line
}

// The person's carry goes at once where the person asks it, and
// nothing a session's process holds may keep it: where the kernel
// never answers what that process is, as of a file under a mount
// that stopped answering, the carry goes on all the same, and its
// line keeps the word its presence names, as it did before any
// carry of the person's looked at a process.
#[tokio::test]
async fn a_desks_session_whose_process_is_never_told_is_carried_with_its_presences_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    booked_here(&desk, &asked_just_now(true));
    let line = Box::pin(carried_past_a_look(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "the line of the person's carry of a session whose process the kernel never told \
         of keeps that nobody attends it, by the hold its presence names: {line}"
    );
}

// And the starter of that hold: the cell the book names as starting
// the hold the session's presence names.
#[tokio::test]
async fn a_desks_session_whose_process_is_never_told_is_carried_with_its_presences_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    let at = jiff::Timestamp::now().as_millisecond();
    let agents = json!({"at": at, "by": By::Agent(crate::declared::Kind::Fence),
                        "started_by": "KESTRL"});
    booked_here(&desk, &agents);
    let line = Box::pin(carried_past_a_look(dir.path(), &desk)).await;
    assert_eq!(
        line.get("starter"),
        Some(&json!("KESTRL")),
        "the line of the person's carry of a session whose process the kernel never told \
         of names the cell its book says started the hold its presence names: {line}"
    );
}

/// What a session says besides that names the wake file of
/// [`HELD`], the hold it runs in.
fn its_holds_wake(held: &Path) -> Value {
    json!({"wake": hold::wake(held, HELD)})
}

// A pi that a held session started runs below that session's pi,
// in its hold, and no look at its process proves that hold its
// own: a hold is the session's it was started for. The person's
// carry of the lower one reads its hold as its presence names it,
// by the wake file it was started with, so where nobody attends
// that hold its line keeps the word.
#[tokio::test]
async fn a_desks_session_below_anothers_pi_that_the_person_carries_keeps_the_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), its_holds_wake, Some(HELD)).await;
    // The hold's program is another session's pi, and this one's
    // runs below it.
    let socket = dir.path().join("work.sock");
    records(&held_of(&socket), HELD, Some(P7004.cast_unsigned()));
    above_harbours_pi(&desk, &socket);
    let session = listed(&desk, "s-harbour");
    assert_eq!(
        session.held.as_deref(),
        Some(HELD),
        "its presence leads its node to that hold still: {:?}",
        session.presence
    );
    booked_here(&desk, &asked_just_now(true));
    let line = Box::pin(persons_carry_kept(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "the line of the person's carry of a session whose pi runs below another's, in a \
         hold nobody attends, keeps that nobody attends it: {line}"
    );
}

/// What a session says besides that says a pi host holds it, so
/// that it names no hold of its own.
fn a_host_holds_it(_held: &Path) -> Value {
    json!({"hosted": {"host": "x-background", "conversation": "c7"}})
}

/// What a session says besides that says it is parked by the wake
/// file of [`OTHER`], the hold beside its own.
fn parked_by_anothers_wake(held: &Path) -> Value {
    json!({"state": "parked", "wake": hold::wake(held, OTHER)})
}

// The security register's thin of 12 December 2026: the person's
// carry proved no owner of the session it carries, so its line's
// words were read of the hold the session's own presence leads its
// node to. A session nobody attends that said a pi host holds it
// named no hold, and a desk's node keeps no record of seats to read
// one off, so it left as one somebody attends. The person's carry
// reads the hold that the process proved to own the session runs
// in, as a judged carry does.
#[tokio::test]
async fn a_desks_session_saying_a_host_holds_it_leaves_with_the_word_of_the_hold_it_runs_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), a_host_holds_it, None).await;
    booked_here(&desk, &asked_just_now(true));
    let line = Box::pin(persons_carry_kept(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "the line of the person's carry of a session that says a host holds it keeps that \
         nobody attends it, by the hold its process runs in: {line}"
    );
}

// That proof holds the carried session's own claim to its log: a
// process that holds no log of the session open isn't proved to
// own it, whatever else backs its claim, and the line is read as
// the session's presence names it, here of no hold.
#[tokio::test]
async fn a_desks_session_whose_process_holds_no_log_of_it_is_read_by_its_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), a_host_holds_it, None).await;
    let log = procs_of(&dir.path().join("work.sock"))
        .join(P7003.to_string())
        .join("fd")
        .join("3");
    fs::remove_file(log).expect("its process holds its log no longer");
    booked_here(&desk, &asked_just_now(true));
    let line = Box::pin(persons_carry_kept(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        None,
        "the line of the person's carry of a session whose process holds no log of it keeps \
         a word its presence names no hold for: {line}"
    );
}

// And one that said it was parked by the wake file of the hold
// beside its own, which the book names no start of, left by that
// hold's word: as one somebody attends.
#[tokio::test]
async fn a_desks_session_saying_anothers_wake_leaves_with_the_word_of_the_hold_it_runs_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), parked_by_anothers_wake, Some(OTHER)).await;
    booked_here(&desk, &asked_just_now(true));
    let line = Box::pin(persons_carry_kept(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "the line of the person's carry of a session that says another hold's wake keeps \
         that nobody attends it, by the hold its process runs in: {line}"
    );
}

// Its starter is read of the same hold: the cell the book names as
// starting the hold its process runs in, where by its presence's
// word it left with the starter of the hold beside, here none.
#[tokio::test]
async fn a_desks_session_saying_anothers_wake_leaves_with_the_starter_of_the_hold_it_runs_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), parked_by_anothers_wake, Some(OTHER)).await;
    let at = jiff::Timestamp::now().as_millisecond();
    let agents = json!({"at": at, "by": By::Agent(crate::declared::Kind::Fence),
                        "started_by": "KESTRL"});
    booked_here(&desk, &agents);
    let line = Box::pin(persons_carry_kept(dir.path(), &desk)).await;
    assert_eq!(
        line.get("starter"),
        Some(&json!("KESTRL")),
        "the line of the person's carry of a session that says another hold's wake names \
         the cell its book says started the hold its process runs in: {line}"
    );
}

// The person's carry looks at its session's process now, and that
// look stands where the carry went at once before. So it is waited
// for five seconds and no longer, and the log says, once and
// naming the session, that its line was read with no answer from
// that look: a line read by the presence alone is one the session
// could have written for itself, which whoever reads the log is
// told of.
#[tokio::test]
async fn a_desks_session_whose_look_never_answers_is_said_once_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    booked_here(&desk, &asked_just_now(true));
    let before = crate::lines::said().len();
    Box::pin(carried_past_a_look(dir.path(), &desk)).await;
    let said = crate::lines::said();
    let why = "the carry of s-harbour had no answer within 5 s from the look at its \
               session's process, so its line is read as its presence names it";
    let told = said[before..].iter().filter(|line| line.as_str() == why);
    assert_eq!(
        told.count(),
        1,
        "the log says once, naming the session, that the look gave no answer: {said:?}"
    );
}
