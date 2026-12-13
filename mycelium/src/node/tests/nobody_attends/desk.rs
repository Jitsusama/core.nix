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

/// When a process started, as the kernel never tells it: the pipe
/// laid where it was told, and the hold on that pipe that keeps the
/// look that came to read it waiting.
pub(in crate::node::tests) struct NeverTold {
    at: PathBuf,
    held: Option<fs::File>,
}

impl Drop for NeverTold {
    // The pipe is moved to a name no look knows before its hold
    // goes. A look that first reaches the pipe once its hold is gone
    // opens a pipe nobody holds, and such an open waits for as long
    // as nobody does: its thread would never end, nor a runtime that
    // waits for it. With the name gone first, an open that finds the
    // pipe finds it held, and every later one finds no file. Then
    // every look at its read is ended before this answers, which the
    // hold's going alone does on one kernel and not on another.
    fn drop(&mut self) {
        let aside = self.at.with_extension("let-go");
        let moved = fs::rename(&self.at, &aside);
        drop(self.held.take());
        let ended = moved.and_then(|()| read_by_nothing(&aside));
        let gone = fs::remove_file(&aside);
        if !std::thread::panicking() {
            ended.expect("each look at the pipe ends once its hold is let go");
            gone.expect("the pipe is taken away once nothing reads it");
        }
    }
}

/// Ends every read of the pipe `at`, which nothing holds to write
/// and no look can come to any more, and answers once nothing has
/// it open to read. Some kernels hand a pipe's end to one of the
/// readers waiting at it and leave the rest reading for good; each
/// hold taken and let go again ends a reader more, and an open to
/// write that waits on nothing is refused once none is left. It is
/// tried within [`LOOKS_WITHIN`], and fails saying so past that.
fn read_by_nothing(at: &Path) -> io::Result<()> {
    use rustix::fs::{Mode, OFlags};
    let ends = std::time::Instant::now() + LOOKS_WITHIN;
    loop {
        let flags = OFlags::WRONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
        match rustix::fs::open(at, flags, Mode::empty()) {
            Err(rustix::io::Errno::NXIO) => return Ok(()),
            Err(other) => return Err(other.into()),
            Ok(held) => drop(held),
        }
        if std::time::Instant::now() >= ends {
            return Err(io::Error::other(format!(
                "a look still had the pipe open to read {} s after its hold was let go",
                LOOKS_WITHIN.as_secs()
            )));
        }
        std::thread::yield_now();
    }
}

/// How long a look at a process is given to come to its read: long,
/// so a machine kept busy fails no look that would come.
const LOOKS_WITHIN: Duration = Duration::from_secs(30);

/// Lays a pipe, held by nothing, where the kernel's stand-in beside
/// `socket` tells `what` of s-harbour's pi, and answers where it
/// lies: a look that comes to open it waits there for as long as
/// nothing holds its other end.
pub(in crate::node::tests) fn laid_as_a_pipe(socket: &Path, what: &str) -> PathBuf {
    let at = procs_of(socket).join(P7003.to_string()).join(what);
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
/// Letting go of what this answers waits for every look at the pipe
/// to have ended, so no thread of a look outlives its case.
pub(in crate::node::tests) async fn held_under_a_look(at: PathBuf) -> NeverTold {
    use rustix::fs::{Mode, OFlags};
    let ends = std::time::Instant::now() + LOOKS_WITHIN;
    loop {
        let flags = OFlags::WRONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
        if let Ok(held) = rustix::fs::open(&at, flags, Mode::empty()) {
            let held = fs::File::from(held);
            let held = Some(held);
            return NeverTold { at, held };
        }
        if std::time::Instant::now() >= ends {
            let both = fs::OpenOptions::new().read(true).write(true).open(&at);
            drop(both.map(|held| NeverTold {
                at,
                held: Some(held),
            }));
            panic!(
                "no look at the session's process came to read when it started within {} s \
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
    // When its process started is what a look reads of it first.
    let at = laid_as_a_pipe(&dir.join("work.sock"), "stat");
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

// The person's carry goes on where the person asks it, and nothing
// a session's process holds may keep it: where the kernel never
// answers what that process is, as of a file under a mount that
// stopped answering, the carry goes on all the same. Its look
// reads the files of the carried session's own process and of no
// other's, so only that process can hold it, and the proof of a
// session that holds its own look is failed. A session nobody
// attends wins nothing by that: its line keeps the word where the
// book keeps the hold its presence names as one nobody attends.
#[tokio::test]
async fn a_desks_session_whose_look_is_never_answered_keeps_the_word_by_its_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    booked_here(&desk, &asked_just_now(true));
    let line = Box::pin(carried_past_a_look(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "the line of the person's carry of a session whose look was never answered, in a \
         hold nobody attends as its presence names it, keeps no word of it: {line}"
    );
}

// A failed proof makes nobody unattended: where somebody attends
// the hold its presence names, the line says nothing of who
// attends the session.
#[tokio::test]
async fn a_desks_session_whose_look_is_never_answered_keeps_no_word_where_somebody_attends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    booked_here(&desk, &asked_just_now(false));
    let line = Box::pin(carried_past_a_look(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        None,
        "the line of the person's carry of a session whose look was never answered, in a \
         hold somebody attends, keeps a word of who attends it: {line}"
    );
}

// What a failed proof still costs: the word is then read of the
// hold the session's presence names, which is the session's own
// word, and one that says a pi host holds it names none, where a
// desk's node keeps no record of which hold each session runs in.
// So a session nobody attends that holds its own look and says so
// of a host leaves with no word.
#[tokio::test]
async fn a_desks_session_saying_a_host_holds_it_whose_look_is_never_answered_keeps_no_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), a_host_holds_it, None).await;
    booked_here(&desk, &asked_just_now(true));
    let line = Box::pin(carried_past_a_look(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        None,
        "the line of the person's carry of a session whose look was never answered keeps \
         a word its presence names no hold for: {line}"
    );
}

// The starter of the hold its presence names is not kept so: it
// names the cell that may end the session where it lands, and a
// starter read by the presence alone is one the session could have
// written for itself.
#[tokio::test]
async fn a_desks_session_whose_look_is_never_answered_is_carried_with_no_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    let at = jiff::Timestamp::now().as_millisecond();
    let agents = json!({"at": at, "by": By::Agent(crate::declared::Kind::Fence),
                        "started_by": "KESTRL"});
    booked_here(&desk, &agents);
    let line = Box::pin(carried_past_a_look(dir.path(), &desk)).await;
    assert_eq!(
        line.get("starter"),
        None,
        "the line of the person's carry of a session whose look was never answered names \
         a starter, read of the hold its presence names: {line}"
    );
}

/// The line `desk`, under `dir`, keeps of the person's carry of its
/// one session, as [`persons_carry_kept`] asks it, where the kernel
/// never tells the environment of that session's process: a look
/// that read it would wait there for good. Once the carry is done
/// the pipe is held at both its ends, which lets go whatever waits
/// to open it, and its name is taken away before those ends are,
/// so what comes later finds no file.
async fn carried_with_its_environment_never_told(dir: &Path, desk: &Shared<Memory>) -> Value {
    let at = laid_as_a_pipe(&dir.join("work.sock"), "environ");
    let line = Box::pin(persons_carry_kept(dir, desk)).await;
    let both = fs::OpenOptions::new().read(true).write(true).open(&at);
    fs::remove_file(&at).expect("the pipe's name is taken away");
    drop(both.expect("the pipe is held at both its ends"));
    line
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

// A carry the node makes itself is refused where its look gives no
// answer, and proves no hold its session's own where that session's
// pi runs below another's. The word is then read as the person's
// carry reads it there, of the hold the session's presence names,
// so where nobody attends that hold the line keeps the word.
#[tokio::test]
async fn a_desks_session_below_anothers_pi_that_its_node_carries_keeps_the_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), its_holds_wake, Some(HELD)).await;
    let socket = dir.path().join("work.sock");
    records(&held_of(&socket), HELD, Some(P7004.cast_unsigned()));
    above_harbours_pi(&desk, &socket);
    booked_here(&desk, &asked_just_now(true));
    let carried = desk.carry_to_ease(&chose("s-harbour", "tern"), None).await;
    assert_eq!(carried, Ok(()), "its node carries the session");
    let line = carry_kept(&socket);
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "the line of its node's carry of a session whose pi runs below another's, in a \
         hold nobody attends as its presence names it, keeps no word of it: {line}"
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

// The look of the person's carry stands where the carry went at
// once before it looked. So it is waited for five seconds and no
// longer, and the log says, once and naming the session, that its
// line keeps no starter and why: no answer from that look.
#[tokio::test]
async fn a_desks_session_whose_look_never_answers_is_said_once_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    booked_here(&desk, &asked_just_now(true));
    let before = crate::lines::said().len();
    Box::pin(carried_past_a_look(dir.path(), &desk)).await;
    let said = crate::lines::said();
    let why = format!(
        "the carry of s-harbour keeps no starter, where its presence names {HELD}: the look \
         at its process gave no answer within 5 s"
    );
    let told = said[before..].iter().filter(|line| **line == why);
    assert_eq!(
        told.count(),
        1,
        "the log says once, naming the session, that the look gave no answer: {said:?}"
    );
}

/// What the look of the person's carry at s-harbour is asked for,
/// among the looks its node takes at its sessions' processes.
const ASKED_FOR: &str = "the hold s-harbour runs in";

/// Why the proof of the person's carry failed where its look was
/// waited for and gave no answer.
const NO_ANSWER: &str = "the look at its process gave no answer within 5 s";

/// What the look of the person's carry proves of s-harbour on
/// `desk`, where that look is never answered: it is waited for past
/// its bound by the node's clock, held still, and what it says is
/// answered with the hold on the pipe `at` that keeps the look out.
async fn looked_at_and_never_answered(
    desk: &Shared<Memory>,
    at: PathBuf,
) -> (Option<Owned>, NeverTold) {
    tokio::time::pause();
    let looking = tokio::spawn({
        let (desk, harbour) = (desk.clone(), listed(desk, "s-harbour"));
        async move { desk.owned_at_hand(&harbour).await }
    });
    let never = held_under_a_look(at).await;
    for _ in 0..8 {
        if looking.is_finished() {
            break;
        }
        tokio::time::advance(Duration::from_secs(6)).await;
        for _ in 0..32 {
            tokio::task::yield_now().await;
        }
    }
    tokio::time::resume();
    let looked = tokio::time::timeout(PATIENCE, looking)
        .await
        .expect("the carry's look is waited for no longer than its bound")
        .expect("it runs whole");
    (looked, never)
}

/// Waits, by the machine's own clock, until the look `desk` gave up
/// on has given its place back: its thread ends a moment after its
/// read does.
async fn place_given_back(desk: &Shared<Memory>) {
    let ends = std::time::Instant::now() + LOOKS_WITHIN;
    while desk.looks.still_out(ASKED_FOR) {
        assert!(
            std::time::Instant::now() < ends,
            "the look given up on kept its place {} s after its read ended",
            LOOKS_WITHIN.as_secs()
        );
        tokio::task::yield_now().await;
    }
}

// The look of the person's carry is one of the node's own, held to
// their bounds: nothing bounded how many such looks stood, each
// keeping a thread, where a session that holds its own look was
// carried again and again. While one given up on is out no second
// is begun for that session, the proof failing at once and saying
// so, and once it has answered a look is begun again: here one that
// proves nothing, the pipe that told when its process started gone.
#[tokio::test]
async fn a_desks_session_whose_look_is_still_out_is_looked_at_by_no_second() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    let at = laid_as_a_pipe(&dir.path().join("work.sock"), "stat");
    let (first, never) = looked_at_and_never_answered(&desk, at).await;
    assert_eq!(
        first,
        Some(Err(NO_ANSWER.to_owned())),
        "the first look is waited for its bound and its proof fails saying so"
    );
    // By the machine's own clock: a second look would come to the
    // pipe, wait its five seconds there and say the first's words.
    let second = desk.owned_at_hand(&listed(&desk, "s-harbour")).await;
    assert_eq!(
        second,
        Some(Err(
            "a look at its process that was given up on has not answered, so no second is \
             begun"
                .to_owned()
        )),
        "while the look given up on is out, the next carry's proof fails at once, saying \
         no second look is begun"
    );
    assert_eq!(
        desk.looks.out(),
        1,
        "the look given up on keeps the one place and the one thread, and the carry after \
         it took no second"
    );
    drop(never);
    place_given_back(&desk).await;
    let third = desk.owned_at_hand(&listed(&desk, "s-harbour")).await;
    assert_eq!(
        third, None,
        "once the look given up on answered, a look is begun again, and proves nothing \
         of a process nothing tells the start of"
    );
}

// What the log says of each look given up on it says of the carry's:
// that it is waited for no longer and keeps its thread, once, by
// what it was asked for, which names the session.
#[tokio::test]
async fn a_desks_look_given_up_on_is_said_among_its_nodes_looks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    booked_here(&desk, &asked_just_now(true));
    Box::pin(carried_past_a_look(dir.path(), &desk)).await;
    let left = format!(
        "skiff's look at its sessions' processes, asked for {ASKED_FOR}, had not answered \
         when its ask was let go and is waited for no longer: it keeps its thread until it \
         answers, as each look given up on does, 8 at the most, and the log says once all \
         have answered"
    );
    assert_eq!(
        crate::lines::said_holding(ASKED_FOR),
        vec![left],
        "the log says once, among the node's looks, that the carry's was given up on"
    );
}

// The carry's look takes a place among the eight the node takes at
// once. While each is kept by a look given up on none is begun, and
// the person's carry goes on all the same, its proof failed: its
// line keeps no starter, and the log says why in the words an ask
// refused a look is told, to the end of why: nobody asked for the
// line, so it tells no asker when to ask again. An ask refused the
// same look reads the same to there, and then how its refusal ends.
#[tokio::test]
async fn a_desks_session_is_carried_with_no_starter_while_no_look_may_begin() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    let at = jiff::Timestamp::now().as_millisecond();
    let agents = json!({"at": at, "by": By::Agent(crate::declared::Kind::Fence),
                        "started_by": "KESTRL"});
    booked_here(&desk, &agents);
    let at = laid_as_a_pipe(&dir.path().join("work.sock"), "stat");
    tokio::time::pause();
    let asking: Vec<_> = (0..8)
        .map(|_| {
            let desk = desk.clone();
            tokio::spawn(async move { desk.shown_owned("s-harbour").await.is_err() })
        })
        .collect();
    let never = held_under_a_look(at).await;
    for _ in 0..2 {
        tokio::time::advance(Duration::from_secs(121)).await;
        for _ in 0..32 {
            tokio::task::yield_now().await;
        }
    }
    tokio::time::resume();
    for asking in asking {
        let refused = tokio::time::timeout(PATIENCE, asking).await;
        assert!(
            matches!(refused, Ok(Ok(true))),
            "each of eight asks of its fence is refused, its look given up on: {refused:?}"
        );
    }
    let ninth = desk.shown_owned("s-harbour").await.err();
    let line = Box::pin(persons_carry_kept(dir.path(), &desk)).await;
    drop(never);
    assert_eq!(
        line.get("starter"),
        None,
        "the line of the person's carry names a starter though no look could be begun: {line}"
    );
    let none = "couldn't be told: none of the 8 looks skiff takes at once at its sessions' \
                processes has answered, each given up on, so it begins no more until one does";
    assert_eq!(
        ninth,
        Some(format!(
            "the fence it runs in {none}; asking again works once such a look answers, \
             which is for whoever keeps skiff to bring about, as no call of a session's \
             does: a session that meets this tells its orchestrator, as a finding"
        )),
        "a ninth ask is refused at once, and told after why how its refusal ends"
    );
    let why = format!(
        "the carry of s-harbour keeps no starter, where its presence names {HELD}: \
         {ASKED_FOR} {none}"
    );
    let said = crate::lines::said_holding("keeps no starter");
    assert_eq!(
        said,
        vec![why],
        "the log says once why the carry keeps no starter: no look could be begun"
    );
}

// The look of the person's carry reads no fence: the carry proves
// which hold its session runs in and nothing of what fences it. So
// the environment of the session's process, which tells its fence,
// is not read, and a process the kernel never tells it of is
// carried by what its process proves all the same: here a session
// that says a host holds it, which by its presence names no hold.
#[tokio::test]
async fn a_desks_session_whose_environment_is_never_told_leaves_by_what_its_process_proves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), a_host_holds_it, None).await;
    booked_here(&desk, &asked_just_now(true));
    let line = Box::pin(carried_with_its_environment_never_told(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "the line of the person's carry of a session whose process's environment is never \
         told keeps that nobody attends it, by the hold its process runs in: {line}"
    );
}

/// Stands a second session on `desk`, s-above, claiming a pi of
/// its own that holds no log of it, with the pi of s-harbour
/// running below that pi.
fn above_harbours_pi_holding_no_log(desk: &Shared<Memory>, socket: &Path) {
    let at = jiff::Timestamp::now().to_string();
    let above = json!({
        "session": "s-above", "addresses": ["above"], "groups": [], "busy": false,
        "state": "listening", "at": at, "fence": "strict",
        "owner": {"pid": P7004, "startTicks": started_at(P7004)},
    });
    desk.store.start_here("s-above", above, true);
    pi_runs(socket, P7004, STRICT);
    let status = procs_of(socket).join(P7003.to_string()).join("status");
    fs::write(status, format!("Name:\tpi\nPPid:\t{P7004}\n")).expect("its parent is told");
    desk.read_sessions();
}

// What that look costs: the claims beside the carried session's
// are counted by what the kernel and their hosts say of them, no
// file their processes hold being read, so one whose process holds
// no log of its session counts beside all the same. A hold such a
// process runs in, and not below the carried session's, is then
// not known to be the carried session's own, and its line is read
// as its presence names it: here of no hold, so with no word.
#[tokio::test]
async fn a_desks_session_below_a_pi_that_only_claims_a_session_is_read_by_its_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), a_host_holds_it, None).await;
    let socket = dir.path().join("work.sock");
    records(&held_of(&socket), HELD, Some(P7004.cast_unsigned()));
    above_harbours_pi_holding_no_log(&desk, &socket);
    booked_here(&desk, &asked_just_now(true));
    let line = Box::pin(persons_carry_kept(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        None,
        "the line of the person's carry of a session whose pi runs below one another \
         session only claims keeps a word its presence names no hold for: {line}"
    );
}
