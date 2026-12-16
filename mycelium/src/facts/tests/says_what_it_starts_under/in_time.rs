//! The tests of how long a machine's measure waits for its reading
//! of the link its sessions' harness stands at: the wait it is
//! handed, for a reading on a thread of its own, and for no second
//! reading while one is out. The reading that is held is held until
//! its case frees it, by no clock, and gives up aloud where half a
//! minute frees it of nothing; one that is to answer is waited for
//! half a minute, so a busy machine reds no case.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::super::super::built_from::Looked;
use super::super::super::{BuiltFrom, SystemFiles};
use super::super::says_its_work_disk::gives_up::until_freed;
use super::{COMMIT, measured, pointed_at, profile};

/// What the log knows the link a measure reads as.
const HARNESS: &str = "the link of this machine's sessions' harness";

// A link whose reading isn't done within the wait a machine's own
// measure gives it, a second, says nothing for that measure, and
// the log is told why; while that reading is out a measure says
// nothing, waits for nothing and begins no reading more, be it
// asked of the link alone or of the whole machine. Once it ends
// the link is read anew, by a reading of its own, and the log is
// told once that the outage ended. A reading made on its measure's
// own thread is held there until it gives up, which fails this
// case by name.
#[test]
fn a_link_not_read_in_time_says_nothing_until_that_reading_ends_and_holds_no_measure() {
    let home = tempfile::tempdir().expect("a folder");
    pointed_at(home.path(), COMMIT, None);
    let link = profile(home.path());
    let count = Arc::new(AtomicUsize::new(0));
    let counted = |count: &Arc<AtomicUsize>| {
        let count = Arc::clone(count);
        move |link: &Path| {
            count.fetch_add(1, Ordering::SeqCst);
            Looked::at(link)
        }
    };
    let (free, wait) = until_freed();
    let reads = counted(&count);
    let held = move |link: &Path| {
        wait();
        reads(link)
    };
    let begun = || count.load(Ordering::SeqCst);
    let patience = Duration::from_secs(30);
    let commit = |read: Option<BuiltFrom>| read.map(|read| read.commit);

    let its_own = SystemFiles::here().harness_within;
    let late = BuiltFrom::starts_under_by(&link, its_own, held);
    assert_eq!(
        commit(late),
        None,
        "a reading not done in time says nothing"
    );
    let out = BuiltFrom::starts_under_by(&link, patience, counted(&count));
    assert_eq!(commit(out), None, "nor does a measure while it is out");
    assert_eq!(begun(), 0, "which begins no reading of its own");
    assert_eq!(
        measured(home.path()).0,
        Value::Null,
        "nor does the machine's whole measure, which reads by the same list"
    );
    drop(free);
    let until = Instant::now() + patience;
    let anew = std::iter::repeat_with(|| {
        std::thread::yield_now();
        commit(BuiltFrom::starts_under_by(&link, patience, counted(&count)))
    });
    let anew = anew.take_while(|_| Instant::now() < until).flatten().next();
    assert_eq!(
        anew.as_deref(),
        Some(COMMIT),
        "the link is read anew once the late reading has ended"
    );
    assert_eq!(
        begun(),
        2,
        "by one reading more than the late one, begun once that had ended"
    );
    let at = link.display();
    let told = [
        format!(
            "{HARNESS} at {at} wasn't read within 1 s, so its measure says none of it and \
             begins no other read until that one ends"
        ),
        format!(
            "the read of {HARNESS} at {at} that wasn't done within 1 s has ended, so it is \
             read anew"
        ),
    ];
    assert_eq!(
        crate::lines::said_holding(HARNESS),
        told,
        "the log is told of the outage and of its end, once each"
    );
}
