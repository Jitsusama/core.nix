//! The tests of how long a machine's measure waits for its work
//! disk: a second, for a read on a thread of its own, and for no
//! second read while one is out. Only a read that is held is waited
//! for the measure's own second, and it is held until its case
//! frees it, by no clock; one that is to answer is waited for half
//! a minute. So a busy machine reds no case. A held read that half
//! a minute frees of nothing gives up and fails its case by name,
//! so a measure that waits for its read without end hangs no case.

use std::fs::File;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use rustix::fs::{Mode, OFlags};

use super::gives_up::{Frees, until_freed};
use super::{apart_from, disk_of, record_in};
use crate::facts::WorkDisk;

/// What the log knows the disk a measure reads as.
const DISK: &str = "this machine's work disk";

/// How long a read that is to answer is waited for here: far past
/// what a busy machine takes to give one.
const ANSWERS: Duration = Duration::from_secs(30);

/// A way to open a data home that answers only once what it gives
/// beside is dropped, as a case does when it ends and as it fails,
/// and then opens it as a folder. Each read that reaches it is
/// counted in `begun`. A read that reaches it on the thread that
/// asked for this way is refused aloud, since it would hold that
/// thread, the case's own, for good. One that isn't freed within
/// half a minute gives up aloud, and what frees it says so as it
/// is dropped ([`until_freed`]).
fn held(
    begun: &Arc<AtomicUsize>,
) -> (
    Frees,
    impl FnOnce(&Path) -> rustix::io::Result<File> + Send + 'static,
) {
    let (guard, wait) = until_freed();
    let (begun, asker) = (Arc::clone(begun), std::thread::current().id());
    let open = move |name: &Path| {
        begun.fetch_add(1, Ordering::SeqCst);
        assert_ne!(
            std::thread::current().id(),
            asker,
            "a read is made on a thread of its own, never on its measure's"
        );
        wait();
        rustix::fs::open(name, OFlags::RDONLY | OFlags::DIRECTORY, Mode::empty()).map(File::from)
    };
    (guard, open)
}

/// A way to open a data home that answers at once, each read that
/// reaches it counted in `begun`.
fn at_once(
    begun: &Arc<AtomicUsize>,
) -> impl FnOnce(&Path) -> rustix::io::Result<File> + Send + 'static {
    let (free, open) = held(begun);
    drop(free);
    open
}

/// A way to open a data home that ends its read having answered
/// nothing.
fn ends_unanswered(_: &Path) -> rustix::io::Result<File> {
    panic!("a read that ends with no answer")
}

/// What the log is told as a read of the work disk at `data_home`
/// isn't done in time.
fn out(data_home: &Path) -> String {
    format!(
        "{DISK} at {} wasn't read within 1 s, so its measure says none of it and begins no \
         other read until that one ends",
        data_home.display()
    )
}

/// What the log is told once that read has ended.
fn ended(data_home: &Path) -> String {
    format!(
        "the read of {DISK} at {} that wasn't done within 1 s has ended, so it is read anew",
        data_home.display()
    )
}

/// The size of the work disk a machine reads whose home is `home`
/// and whose node looks for the record at `record`, by a read that
/// is to answer: each read it begins is counted in `begun`.
fn size_read(home: &Path, record: &Path, begun: &Arc<AtomicUsize>) -> Option<u64> {
    WorkDisk::read_within(home, Some(record), at_once(begun), ANSWERS).map(|disk| disk.size)
}

/// [`size_read`], asked again for as long as [`ANSWERS`] until a
/// read says a size, this thread yielding between: a read that was
/// out ends on a thread of its own, a moment after its disk answers.
fn size_once_read(home: &Path, record: &Path, begun: &Arc<AtomicUsize>) -> Option<u64> {
    let until = Instant::now() + ANSWERS;
    std::iter::repeat_with(|| {
        std::thread::yield_now();
        size_read(home, record, begun)
    })
    .take_while(|_| Instant::now() < until)
    .flatten()
    .next()
}

// A work disk whose read isn't done within a second says nothing
// for that measure, the key absent, and the log is told why.
#[test]
fn a_work_disk_not_read_within_a_second_is_none_said_for_that_measure() {
    let shared = tempfile::tempdir().expect("a folder");
    let (record, apart) = (record_in(shared.path()), apart_from(shared.path()));
    let (free, open) = held(&Arc::default());

    assert_eq!(
        WorkDisk::read_by(apart, Some(&record), open),
        None,
        "a disk that answers nothing until it is freed holds a measure a second"
    );
    assert_eq!(
        crate::lines::said_holding(DISK),
        [out(shared.path())],
        "and the log is told that it wasn't read"
    );
    drop(free);
}

// While that read is out each measure says nothing of the disk and
// begins no read more, and the log is told once for the outage,
// never once a measure.
#[test]
fn no_other_read_of_a_work_disk_is_begun_while_one_is_out() {
    let shared = tempfile::tempdir().expect("a folder");
    let (record, apart) = (record_in(shared.path()), apart_from(shared.path()));
    let begun = Arc::default();
    let (free, open) = held(&begun);

    assert_eq!(
        WorkDisk::read_by(apart, Some(&record), open),
        None,
        "the measure whose read isn't done in time"
    );
    let after = [(); 2].map(|()| WorkDisk::read_by(apart, Some(&record), held(&begun).1));
    assert_eq!(after, [None, None], "each measure after it says no disk");
    assert_eq!(
        begun.load(Ordering::SeqCst),
        1,
        "and begins no read while the first is out"
    );
    assert_eq!(
        crate::lines::said_holding(DISK),
        [out(shared.path())],
        "one line for the outage, however many measures it spans"
    );
    drop(free);
}

// Once the read that was out ends, the next measure reads the disk
// anew and says it, by a read of its own and never by what the late
// one came to, and the log is told once that the outage ended; a
// measure after that says the disk and tells the log no more.
#[test]
fn a_work_disk_is_read_anew_once_the_read_that_was_out_ends() {
    let shared = tempfile::tempdir().expect("a folder");
    let (record, apart) = (record_in(shared.path()), apart_from(shared.path()));
    let size = Some(disk_of(shared.path()).0);
    let begun = Arc::default();
    let (free, open) = held(&begun);

    assert_eq!(
        WorkDisk::read_by(apart, Some(&record), open),
        None,
        "the measure whose read isn't done in time"
    );
    drop(free);
    assert_eq!(
        size_once_read(apart, &record, &begun),
        size,
        "the disk is said again once that read has ended"
    );
    assert_eq!(
        begun.load(Ordering::SeqCst),
        2,
        "by one read more, begun once the late one ended"
    );
    assert_eq!(
        size_read(apart, &record, &begun),
        size,
        "and by the measure after"
    );
    assert_eq!(
        crate::lines::said_holding(DISK),
        [out(shared.path()), ended(shared.path())],
        "the log is told of the outage and of its end, once each"
    );
}

// A read that is out holds only its own disk: a data home elsewhere
// is read all the same.
#[test]
fn a_read_that_is_out_holds_no_other_data_homes_disk() {
    let (slow, quick) = (tempfile::tempdir(), tempfile::tempdir());
    let (slow, quick) = (slow.expect("a folder"), quick.expect("another"));
    let apart = apart_from(slow.path());
    let (free, open) = held(&Arc::default());

    assert_eq!(
        WorkDisk::read_by(apart, Some(&record_in(slow.path())), open),
        None,
        "the measure whose read isn't done in time"
    );
    assert_eq!(
        size_read(apart, &record_in(quick.path()), &Arc::default()),
        Some(disk_of(quick.path()).0),
        "a data home elsewhere is read while that read is out"
    );
    drop(free);
}

// A read that ends having answered nothing is none said for that
// measure and nothing out: the measure after reads the disk, and
// the log is told of no disk that didn't answer.
#[test]
fn a_read_that_ends_with_no_answer_is_none_said_and_nothing_out() {
    let shared = tempfile::tempdir().expect("a folder");
    let (record, apart) = (record_in(shared.path()), apart_from(shared.path()));

    assert_eq!(
        WorkDisk::read_within(apart, Some(&record), ends_unanswered, ANSWERS),
        None,
        "a read that ends with no answer says no disk"
    );
    assert_eq!(
        size_read(apart, &record, &Arc::default()),
        Some(disk_of(shared.path()).0),
        "the measure after it reads the disk"
    );
    assert_eq!(
        crate::lines::said_holding(DISK),
        [""; 0],
        "and the log is told of no read that wasn't done in time"
    );
}
