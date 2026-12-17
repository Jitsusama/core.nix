//! How the records of what is held are read ([`super::held`]): each
//! without waiting, through no link, and only as a plain file of a
//! bounded length.

use super::{Held, held, socket};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Keeps in `dir` a hold `id` of this process's: its socket, and its
/// record followed by spaces, as JSON lets one be, until it is `long`
/// bytes, or as it is written where that is longer.
fn holds(dir: &Path, id: &str, long: usize) {
    let one = Held {
        id: id.to_owned(),
        command: vec!["pi".to_owned()],
        folder: dir.to_owned(),
        holder: std::process::id(),
        pid: std::process::id(),
        parked: false,
        since: "2026-11-23T13:11:00Z".to_owned(),
        joined: None,
        unjoined_since: None,
        windows: Vec::new(),
    };
    let mut record = serde_json::to_vec(&one).expect("a record");
    record.resize(record.len().max(long), b' ');
    fs::write(dir.join(format!("{id}.json")), record).expect("it is written");
    fs::write(socket(dir, id), b"").expect("its socket stands in");
}

/// The ids `held` reads in `dir`, sorted, so nothing here leans on
/// the order a folder gives its names in.
fn ids_held(dir: &Path) -> Vec<String> {
    let mut ids: Vec<String> = held(dir).into_iter().map(|one| one.id).collect();
    ids.sort();
    ids
}

// ISXEG8 39259cf3 (#713 E), round 000088: every reader of what is
// held, the node's one thread among them, waited for good on a pipe
// a held program left among the records.
#[test]
fn what_is_held_is_read_while_a_pipe_stands_among_its_records() {
    use rustix::fs::{Mode, OFlags};
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", 0);
    let pipe = dir.path().join("gh78.json");
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "a pipe made");
    let (told, heard) = std::sync::mpsc::channel();
    let folder = dir.path().to_owned();
    let reading = std::thread::spawn(move || {
        let _ = told.send(ids_held(&folder));
    });
    let read = heard.recv_timeout(Duration::from_secs(10));
    // A read that waits on the pipe is let go by a writer that stays
    // a while, as either kernel wants one, so this ends either way.
    let began = Instant::now();
    while !reading.is_finished() {
        assert!(
            began.elapsed() < Duration::from_secs(30),
            "a read that waits on something other than the pipe never ends"
        );
        let flags = OFlags::WRONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let writer = rustix::fs::open(&pipe, flags, Mode::empty());
        std::thread::sleep(Duration::from_millis(10));
        drop(writer);
    }
    assert_eq!(
        read.expect("what is held is read while a pipe stands among its records"),
        ["ab12"],
        "the plain record alone"
    );
}

// Round council-20261205T185859974-000004 (F10) on #1098, and KP0L6A
// d004fbc7: a running hold whose record went past the bound left
// every list in silence.
#[test]
fn a_record_passed_over_for_its_length_is_said_once() {
    // The most bytes of a record that are read.
    const MOST: usize = 8 << 20;
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "cd34", MOST);
    holds(dir.path(), "ef56", MOST + 1);
    assert_eq!(ids_held(dir.path()), ["cd34"], "the one within the bound");
    assert_eq!(ids_held(dir.path()), ["cd34"], "and so again");
    let folder = dir.path().display().to_string();
    let said: Vec<String> = crate::lines::said()
        .into_iter()
        .filter(|line| line.contains(&folder))
        .collect();
    assert_eq!(
        said.len(),
        1,
        "one line however often it is read, and none of the record as long as the \
         bound: {said:?}"
    );
    assert!(
        said[0].contains("ef56.json") && said[0].contains("longer than"),
        "it names the record and says why: {said:?}"
    );
}

// Round 000093: what a held program leaves among the records is read
// only so far and through no link, and a record as long as the bound
// is a record still. This holds what is listed, not that the length
// is asked before the read: either refuses the longer one.
#[test]
fn a_record_is_read_through_no_link_and_only_so_long() {
    // The most bytes of a record that are read.
    const MOST: usize = 8 << 20;
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", 0);
    // One as long as a record may be, and one a byte longer: each a
    // whole record, then spaces.
    holds(dir.path(), "cd34", MOST);
    holds(dir.path(), "ef56", MOST + 1);
    // One reached only through a link, as nothing a holder writes is.
    holds(dir.path(), "gh78", 0);
    let kept = dir.path().join("gh78.kept");
    fs::rename(dir.path().join("gh78.json"), &kept).expect("it is moved");
    std::os::unix::fs::symlink(&kept, dir.path().join("gh78.json")).expect("a link made");
    assert_eq!(
        ids_held(dir.path()),
        ["ab12", "cd34"],
        "the plain records of no more than the bound: not the one a byte past it, nor \
         one behind a link"
    );
}

/// Says the record of the hold `id` in `dir` was last written long
/// ago, in 2001, as no holder of this boot left it.
fn written_long_ago(dir: &Path, id: &str) {
    let long_ago = std::time::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    fs::File::options()
        .write(true)
        .open(dir.join(format!("{id}.json")))
        .and_then(|file| file.set_modified(long_ago))
        .expect("the record's time is set");
}

/// Has the record of the hold `id` in `dir` name `boot` as the boot
/// its holder wrote it in.
fn names_boot(dir: &Path, id: &str, boot: &str) {
    let path = dir.join(format!("{id}.json"));
    let said = fs::read(&path).expect("the record is read");
    let mut record: serde_json::Value = serde_json::from_slice(&said).expect("a record");
    record["boot"] = boot.into();
    fs::write(&path, serde_json::to_vec(&record).expect("a record")).expect("it is written");
}

/// What the log said of `dir`.
fn said_of(dir: &Path) -> Vec<String> {
    let folder = dir.display().to_string();
    crate::lines::said()
        .into_iter()
        .filter(|line| line.contains(&folder))
        .collect()
}

// A lead's ruling of 10 Dec 2026, a term for a Mac, as a security
// reader and the keeper of holds had it cut: a record an earlier boot
// left is told by the boot it names, never by a clock, since a clock
// set forward after a holder wrote would take a hold that lives out
// of every list. So one naming this boot is held whenever written.
#[test]
fn a_record_naming_this_boot_is_held_whenever_it_was_written() {
    // Where this machine names no boot there is none to tell a
    // record by, and nothing here to hold.
    let Some(boot) = crate::facts::boot_id() else {
        return;
    };
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", 0);
    names_boot(dir.path(), "ab12", &boot);
    written_long_ago(dir.path(), "ab12");
    assert_eq!(ids_held(dir.path()), ["ab12"], "this boot's, by its word");
    let said = said_of(dir.path());
    assert!(said.is_empty(), "and the log says nothing of it: {said:?}");
}

// The same ruling. A holder of an earlier build names no boot. Linux
// keeps the holders' folder where a boot empties it, so such a
// record there is this boot's and is never judged by when it was
// written: only a Mac, which may keep that folder, falls to that.
#[cfg(target_os = "linux")]
#[test]
fn a_record_naming_no_boot_is_held_on_linux_whenever_it_was_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", 0);
    written_long_ago(dir.path(), "ab12");
    assert_eq!(ids_held(dir.path()), ["ab12"], "read as it always was");
    let said = said_of(dir.path());
    assert!(said.is_empty(), "and the log says nothing of it: {said:?}");
}

// The same ruling. A Mac may keep its holders' folder through a
// boot, so a record whose holder the boot ended lay there still with
// its socket, and read as held wherever that holder's number had
// gone to another process of the account: a session the boot ended
// was then taken for held, and came back by nothing.
#[test]
fn a_record_naming_another_boot_is_passed_over_and_said_once() {
    // Where this machine names no boot there is none to tell a
    // record by, and nothing here to hold.
    let Some(boot) = crate::facts::boot_id() else {
        return;
    };
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", 0);
    names_boot(dir.path(), "ab12", &boot);
    holds(dir.path(), "cd34", 0);
    names_boot(dir.path(), "cd34", "0b5e4c1a-55f2-4b7e-9c2d-3a1f6e8d7b40");
    assert_eq!(
        ids_held(dir.path()),
        ["ab12"],
        "this boot's alone, though a process runs under the other's number"
    );
    assert_eq!(ids_held(dir.path()), ["ab12"], "and so again");
    let said = said_of(dir.path());
    assert_eq!(said.len(), 1, "one line however often it is read: {said:?}");
    assert!(
        said[0].contains("cd34.json") && said[0].contains("names another boot"),
        "it names the record and says why: {said:?}"
    );
    assert!(
        dir.path().join("cd34.json").exists() && socket(dir.path(), "cd34").exists(),
        "and both are left where they lie, for a hand"
    );
}

/// The mark a join of the hold `id` keeps in `dir` while it lives, as
/// PROTOCOL.md says one is made: under a dotted name, locked whole,
/// then named `ID.NONCE.join`, so it never shows unlocked. The lock
/// goes as what this answers is dropped, as the kernel lets a dead
/// join's go.
fn joins(dir: &Path, id: &str, nonce: &str) -> (fs::File, PathBuf) {
    let making = dir.join(format!(".{id}.{nonce}.join"));
    let mark = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&making)
        .expect("a mark is made");
    rustix::fs::flock(&mark, rustix::fs::FlockOperation::LockExclusive).expect("it is locked");
    let path = dir.join(format!("{id}.{nonce}.join"));
    fs::rename(&making, &path).expect("it is named");
    (mark, path)
}

/// When the file at `path` was last written: for a mark its join
/// left and nothing has stamped, when that join began.
fn made(path: &Path) -> jiff::Timestamp {
    let written = fs::metadata(path).and_then(|looked| looked.modified());
    jiff::Timestamp::try_from(written.expect("it is there")).expect("a time")
}

/// The time the mark at `path` says its join left, where the node
/// has written one in it.
fn time_in(path: &Path) -> Option<jiff::Timestamp> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// How many terminals `held` says are joined to the hold `id` in
/// `dir`, and since when none is.
fn counts(dir: &Path, id: &str) -> (Option<u32>, Option<String>) {
    let one = held(dir).into_iter().find(|one| one.id == id);
    let one = one.expect("it is held");
    (one.joined, one.unjoined_since)
}

/// What [`counts`] says of `id` in `dir` once `wanted` holds of it,
/// failing past ten seconds with what it said last.
fn counts_once(
    dir: &Path,
    id: &str,
    wanted: impl Fn(&(Option<u32>, Option<String>)) -> bool,
) -> (Option<u32>, Option<String>) {
    let asked = Instant::now();
    loop {
        let said = counts(dir, id);
        if wanted(&said) {
            return said;
        }
        assert!(
            asked.elapsed() < Duration::from_secs(10),
            "{id} never counted what was waited for; it counted {said:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

// Joel, 9 December 2026: two of his sessions on other machines lost
// their windows and nothing said which. A holder counts the terminals
// joined to it only from the build that brought the count, and runs
// as the program it was started as for as long as its session lives:
// every session he had was on a holder from before, so each read as
// not known. A join is a new process of the build on the path each
// time, so it keeps the count where its holder can't: a mark beside
// the record, locked while the join lives.
#[test]
fn a_hold_whose_holder_counts_nothing_is_counted_by_the_marks_its_joins_keep() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path();
    holds(dir, "ab12", 0);
    holds(dir, "cd34", 0);
    assert_eq!(counts(dir, "ab12"), (None, None), "no join marked it");

    let (first, first_at) = joins(dir, "ab12", "n1");
    assert_eq!(counts(dir, "ab12"), (Some(1), None), "one join lives");
    let (second, second_at) = joins(dir, "ab12", "n2");
    assert_eq!(counts(dir, "ab12"), (Some(2), None), "two joins count two");
    assert_eq!(counts(dir, "cd34"), (None, None), "another hold's marks");

    // A lock is its open file's, and a child this process starts
    // holds a copy of every open file for the instant before it runs
    // its own program; the tests beside this one start many.
    drop(first);
    counts_once(dir, "ab12", |said| said.0 != Some(2));
    assert_eq!(counts(dir, "ab12"), (Some(1), None), "one let go");
    drop(second);
    counts_once(dir, "ab12", |said| said.0 != Some(1));
    // A lock given is knowledge (KP0L6A 6deb6834): both joins have
    // gone, and until the node says when, each mark's own file says
    // since when at the least, which is when its join began.
    let later = made(&first_at).max(made(&second_at)).to_string();
    assert_eq!(
        counts(dir, "ab12"),
        (Some(0), Some(later)),
        "none lives: nobody, since the later of them began"
    );
    fs::write(&first_at, "2026-12-09T01:24:00Z").expect("stamped");
    fs::write(&second_at, "a while ago").expect("stamped with no time");
    assert_eq!(
        counts(dir, "ab12"),
        (Some(0), Some(made(&second_at).to_string())),
        "what is no time says nothing, so its file does"
    );
    fs::write(&second_at, "2026-12-09T01:25:00Z").expect("stamped");
    assert_eq!(
        counts(dir, "ab12"),
        (Some(0), Some("2026-12-09T01:25:00Z".to_owned())),
        "nobody since the last left"
    );
    // One that can't be read is no knowledge of its join.
    fs::create_dir(dir.join("ab12.n5.join")).expect("no plain file");
    assert_eq!(counts(dir, "ab12"), (None, None), "not known, never nobody");
    fs::remove_dir(dir.join("ab12.n5.join")).expect("it goes");
    let (_third, _) = joins(dir, "ab12", "n3");
    assert_eq!(counts(dir, "ab12"), (Some(1), None), "and one joins again");

    // A holder that counts is the one word: its joins' marks, were
    // there any, are not read.
    let mut counting: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("cd34.json")).expect("its record"))
            .expect("a record");
    counting["joined"] = 0.into();
    counting["unjoined_since"] = "2026-12-08T20:16:00Z".into();
    fs::write(dir.join("cd34.json"), counting.to_string()).expect("it counts");
    let (_marked, _) = joins(dir, "cd34", "n4");
    assert_eq!(
        counts(dir, "cd34"),
        (Some(0), Some("2026-12-08T20:16:00Z".to_owned())),
        "its holder's own count"
    );
}

// The same: a join that dies writes nothing as it goes, however it
// died, so the watch of what is held waits on its lock and says when
// the kernel let it go: the moment a window is lost. One found let
// go as the watch begins is stamped then, later than it left and
// still after any start, so it reads lost and never as never joined.
#[tokio::test]
async fn a_join_that_dies_has_its_mark_stamped_the_moment_the_kernel_lets_it_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path();
    holds(dir, "ab12", 0);
    let (before, before_at) = joins(dir, "ab12", "n0");
    drop(before);
    let (gone, gone_at) = joins(dir, "zz99", "n9");
    drop(gone);
    let began = jiff::Timestamp::now();

    let (_watcher, mut told) = super::watch(dir).expect("it is watched");
    let time = |said: &Option<String>| said.as_deref()?.parse::<jiff::Timestamp>().ok();
    // Lost from the first, since its join began; the watch, as it
    // begins, says a time of its own for it.
    let (_, first) = counts_once(dir, "ab12", |said| {
        said.0 == Some(0) && time(&said.1) >= Some(began)
    });
    // A mark of no hold that lies there: the watch removes it as it
    // begins, before it waits on any. Waited for all the same, as a
    // wait's own removal is, never asserted at once (it failed so
    // once on main, in another head's gate, 9 December).
    counts_once(dir, "ab12", |_| !gone_at.exists());

    let (live, live_at) = joins(dir, "ab12", "n1");
    counts_once(dir, "ab12", |said| *said == (Some(1), None));
    let left = jiff::Timestamp::now();
    drop(live);
    // What reads the holds again at each telling, as the node does,
    // comes to read the loss: a telling is heard with the mark
    // stamped, whatever was told of the mark's arrival before it.
    let last = loop {
        let heard = tokio::time::timeout(Duration::from_secs(10), told.recv()).await;
        assert_eq!(heard, Ok(Some(())), "the watch tells of a join's end");
        let (joined, last) = counts(dir, "ab12");
        if joined == Some(0) && time(&last) >= Some(left) {
            break last;
        }
    };
    assert!(
        time(&last) > time(&first),
        "stamped as it was let go: {last:?} after {first:?}"
    );
    assert_eq!(
        fs::read_to_string(&live_at).ok().as_deref().map(str::trim),
        last.as_deref(),
        "the time is kept in its mark"
    );
    counts_once(dir, "ab12", |_| !before_at.exists());
}

// KP0L6A 83e9ff42: the lock is the join's alone. What a join starts,
// or what started beside it, keeps no hold on its mark, so a child
// that outlives a killed join leaves the session reading lost and
// never still joined.
#[tokio::test]
async fn a_join_marks_a_hold_that_counts_nothing_and_no_child_of_its_process_keeps_the_mark() {
    use tokio::sync::mpsc;
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", 0);
    let at = socket(dir.path(), "ab12");
    fs::remove_file(&at).expect("its stand-in goes");
    let listener = tokio::net::UnixListener::bind(&at).expect("a holder listens");
    let holding = tokio::spawn(async move {
        let joined = listener.accept().await.expect("a join arrives");
        std::future::pending::<()>().await;
        drop(joined);
    });
    let (_sizes, sized) = mpsc::unbounded_channel();
    let joining = tokio::spawn(async move {
        super::attach::join(
            &at,
            super::attach::SIZE_UNSAID,
            None,
            tokio::io::empty(),
            tokio::io::sink(),
            sized,
        )
        .await
    });
    let folder = dir.path().to_owned();
    let marked = tokio::task::spawn_blocking(move || {
        counts_once(&folder, "ab12", |said| *said == (Some(1), None))
    });
    marked.await.expect("the join marked its hold");

    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .expect("a child of the join's process");
    joining.abort();
    let _ = joining.await;
    let folder = dir.path().to_owned();
    let let_go =
        tokio::task::spawn_blocking(move || counts_once(&folder, "ab12", |said| said.0 != Some(1)));
    assert_eq!(
        let_go.await.expect("it is read").0,
        Some(0),
        "the join gone, its mark is let go though its child lives"
    );
    let _ = child.kill();
    let _ = child.wait();
    holding.abort();
}

// Council 000097: only the reader's passing over a counting holder's
// marks was held; nothing failed if a join began to mark such a hold,
// whose holder is the one word of who is joined to it.
#[tokio::test]
async fn a_join_of_a_hold_whose_holder_counts_makes_no_mark() {
    use tokio::io::AsyncReadExt as _;
    use tokio::sync::{mpsc, oneshot};
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", 0);
    let record = dir.path().join("ab12.json");
    let mut counting: serde_json::Value =
        serde_json::from_slice(&fs::read(&record).expect("its record")).expect("a record");
    counting["joined"] = 0.into();
    counting["unjoined_since"] = "2026-12-08T20:16:00Z".into();
    fs::write(&record, counting.to_string()).expect("it counts");
    let at = socket(dir.path(), "ab12");
    fs::remove_file(&at).expect("its stand-in goes");
    let listener = tokio::net::UnixListener::bind(&at).expect("a holder listens");
    let (says, said) = oneshot::channel();
    let holding = tokio::spawn(async move {
        let (mut joined, _) = listener.accept().await.expect("a join arrives");
        // Its size is the first thing a join says, after any mark.
        let mut first = [0_u8; 1];
        let _ = joined.read_exact(&mut first).await;
        let _ = says.send(());
        std::future::pending::<()>().await;
        drop(joined);
    });
    let (_sizes, sized) = mpsc::unbounded_channel();
    let joining = tokio::spawn(async move {
        super::attach::join(
            &at,
            super::attach::SIZE_UNSAID,
            None,
            tokio::io::empty(),
            tokio::io::sink(),
            sized,
        )
        .await
    });
    tokio::time::timeout(Duration::from_secs(10), said)
        .await
        .expect("the join says its size")
        .expect("its holder hears it");
    let marks: Vec<String> = fs::read_dir(dir.path())
        .expect("the folder is read")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| {
            Path::new(name)
                .extension()
                .is_some_and(|kind| kind == "join")
        })
        .collect();
    assert_eq!(marks, Vec::<String>::new(), "its holder counts it");
    joining.abort();
    holding.abort();
}

// KP0L6A on #2037: where no time can be written, a wait that ends
// must start no wait that failed before it, or two marks whose waits
// fail at once start each other without end, a thread and a telling
// each turn, until the folder can be written.
#[tokio::test]
async fn waits_that_fail_start_none_again_while_the_folder_stands_unchanged() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path();
    holds(dir, "ab12", 0);
    let (_watcher, mut told) = super::watch(dir).expect("it is watched");
    let (first, _) = joins(dir, "ab12", "n1");
    let (second, _) = joins(dir, "ab12", "n2");
    counts_once(dir, "ab12", |said| said.0 == Some(2));
    // Nothing can be written there now, and nothing there changes.
    fs::set_permissions(dir, fs::Permissions::from_mode(0o500)).expect("it is shut");
    drop((first, second));
    // Each wait's end tells once; told of until nothing more is.
    let quiet = Duration::from_millis(500);
    let mut tellings = 0;
    while tellings <= 64 && matches!(tokio::time::timeout(quiet, told.recv()).await, Ok(Some(()))) {
        tellings += 1;
    }
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).expect("it is opened");
    assert!(
        tellings <= 64,
        "the waits went on starting each other with nothing changed"
    );
}

// Council 000097: a mark that said when its join left stayed after
// its hold had ended, until the next node started, where PROTOCOL.md
// says a mark of a hold that lies there no more is removed.
#[tokio::test]
async fn a_mark_goes_with_its_hold_at_the_next_change() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path();
    holds(dir, "ab12", 0);
    holds(dir, "cd34", 0);
    let (_watcher, _told) = super::watch(dir).expect("it is watched");
    let (gone, gone_at) = joins(dir, "ab12", "n1");
    drop(gone);
    // Stamped, so nothing waits on it any more.
    counts_once(dir, "ab12", |_| {
        fs::read_to_string(&gone_at).is_ok_and(|said| !said.is_empty())
    });
    fs::remove_file(socket(dir, "ab12")).expect("its socket goes");
    fs::remove_file(dir.join("ab12.json")).expect("its record goes");
    counts_once(dir, "cd34", |_| !gone_at.exists());
}

// Council 000097: a wait that ended without saying its time (the
// folder full as the join died, the node out of files) was never
// tried again, and its mark, saying nothing, kept the hold at not
// known for the node's whole life: each later loss hidden. The loss
// is read whether or not the time can be written, and the wait is
// tried again at the next change.
#[tokio::test]
async fn a_wait_that_could_not_say_its_time_hides_no_loss_and_is_tried_again() {
    use std::os::unix::fs::PermissionsExt as _;
    // Root writes whatever a folder's mode says, so only another
    // account shows a time that can't be written.
    if rustix::process::getuid().is_root() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path();
    holds(dir, "ab12", 0);
    // Told of each change by hand, as the watch of the folder tells
    // it, so what is heard here is this test's own and a wait's end
    // (council 000098: with a watch's own tellings among them the
    // folder could be opened before the first wait had failed, and
    // the time then written by a wait that was never tried again).
    let (tell, mut told) = super::joins::telling(dir);
    let (live, live_at) = joins(dir, "ab12", "n1");
    tell.heard(true);
    let began = made(&live_at);
    // Nothing can be written there now, so no time can be said.
    fs::set_permissions(dir, fs::Permissions::from_mode(0o500)).expect("it is shut");
    drop(live);
    let lost = counts_once(dir, "ab12", |said| said.0 == Some(0));
    // The change told above, then the wait's own end.
    for heard in ["the change", "the wait that failed"] {
        let told = tokio::time::timeout(Duration::from_secs(10), told.recv()).await;
        assert_eq!(told, Ok(Some(())), "{heard} is told of");
    }
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).expect("it is opened");
    assert_eq!(
        (lost, time_in(&live_at)),
        ((Some(0), Some(began.to_string())), None),
        "lost, since its join began, though nothing could say when it left"
    );
    // Each change in the folder has what waits look again.
    tell.heard(true);
    let exact = counts_once(dir, "ab12", |said| {
        said.1.as_deref().and_then(|at| at.parse().ok()) > Some(began)
    });
    assert_eq!(
        exact.0,
        Some(0),
        "and the time comes when it can: {exact:?}"
    );
}

/// As many marks of the hold `id` in `dir`, each locked as a living
/// join's, as one watch waits on at a time (PROTOCOL.md: 256).
///
/// A test that fills every wait keeps about 514 files open, each
/// mark and its wait's own copy, and two such run side by side: past
/// the 1024 a process starts with under systemd and the 256 under
/// launchd. So this process is given all it may have first, as the
/// node gives itself. Where it has it already the limit stands, and
/// nothing is kept of the limit it started with, so what this
/// process starts after is spawned as before, never forked
/// ([`crate::open_files::raise_keeping_nothing`]). A raise refused
/// is passed over, as the node carries on past one, though the node
/// says so and this doesn't: a test short of files then fails, and
/// names files only where its own mark can't be made, not where a
/// wait can't open its copy of one.
fn joins_filling_every_wait(dir: &Path, id: &str) -> Vec<(fs::File, PathBuf)> {
    let _ = crate::open_files::raise_keeping_nothing();
    (0..256)
        .map(|nth| joins(dir, id, &format!("k{nth}")))
        .collect()
}

/// Waits until the mark at `path` says a time, answering it, and
/// failing past ten seconds; `changes` runs before each look.
fn said_in(path: &Path, changes: impl Fn()) -> jiff::Timestamp {
    let asked = Instant::now();
    loop {
        changes();
        if let Some(at) = time_in(path) {
            return at;
        }
        assert!(
            asked.elapsed() < Duration::from_secs(10),
            "no time was ever said in {}",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

// Council 000098: nothing held the bound on waits, nor that a mark
// past it is waited on "as a wait ahead of it ends": with the hand
// that gives a freed place on taken out, every test stayed green and
// such a join's end was said only at some later change of the folder.
#[test]
fn a_mark_past_the_most_waited_on_is_waited_on_as_another_wait_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path();
    holds(dir, "ab12", 0);
    let (tell, _told) = super::joins::telling(dir);
    let mut kept = joins_filling_every_wait(dir, "ab12");
    tell.waits();
    // Seen at a change, with every wait taken: it has no place.
    let (last, last_at) = joins(dir, "ab12", "z1");
    tell.heard(true);
    let (first, first_at) = kept.swap_remove(0);
    drop(first);
    said_in(&first_at, || ());
    // Nothing tells of a change from here on: only the place the
    // first wait gave as it ended waits on this one.
    let left = jiff::Timestamp::now();
    drop(last);
    let said = said_in(&last_at, || ());
    assert!(said >= left, "said as it was let go: {said} after {left}");
    assert_eq!(counts(dir, "ab12").0, Some(255), "the rest still joined");
}

// Council 000098: nothing tested that a time left half written by a
// node that died writing it is removed as the next begins to watch,
// nor that a mark a join is still making, dotted too, is left alone.
#[test]
fn a_time_left_half_written_goes_as_a_watch_begins_and_a_mark_being_made_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path();
    holds(dir, "ab12", 0);
    let half = dir.join(".ab12.n1.join.x9.left");
    fs::write(&half, "2026-12-09T01").expect("half a time");
    let making = dir.join(".ab12.n2.join");
    fs::write(&making, "").expect("a mark not yet named");
    let _telling = super::joins::telling(dir);
    assert!(!half.exists(), "the half-written time is removed");
    assert!(making.exists(), "a mark being made is no half-written time");
    assert_eq!(counts(dir, "ab12"), (None, None), "and neither is a mark");
}

// A finding of 9 December 2026: the most that wait at a time turned
// a flood into a starve. One process keeping that many marks locked
// for good took every place, and the end of each honest join that
// came after was then said by nothing, since a place frees only as a
// held mark ends. A mark left without a place is asked at each change
// of the folder, without waiting, whether its join has gone.
#[test]
fn a_mark_left_without_a_wait_is_said_at_the_folders_next_change() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path();
    holds(dir, "ab12", 0);
    let (tell, _told) = super::joins::telling(dir);
    let _kept = joins_filling_every_wait(dir, "ab12");
    tell.waits();
    let (last, last_at) = joins(dir, "ab12", "z1");
    tell.heard(true);
    assert_eq!(
        (counts(dir, "ab12").0, time_in(&last_at)),
        (Some(257), None),
        "while its join lives nothing is said in it"
    );
    let left = jiff::Timestamp::now();
    drop(last);
    // A lock is given once no copy of its open file is left, which
    // a child another test starts holds for an instant, so the
    // change is told until the time is there.
    let said = said_in(&last_at, || tell.heard(true));
    assert!(said >= left, "said once it was let go: {said} after {left}");
    assert_eq!(counts(dir, "ab12").0, Some(256), "the rest still joined");
}
