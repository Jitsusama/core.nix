//! The tests of how long a machine's measure waits for its reading
//! of the link its sessions' harness stands at: the wait its
//! sources say, for a reading on a thread of its own, and for no
//! second reading while one is out. The reading that is held is
//! held until its case frees it, by no clock, and gives up aloud
//! where half a minute frees it of nothing; its end is told by its
//! own thread, so the case asks once after it; one that is to
//! answer is waited for half a minute, so a busy machine reds no
//! case.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use serde_json::Value;

use super::super::super::built_from::Looked;
use super::super::super::{BuiltFrom, Sources};
use super::super::says_its_work_disk::gives_up::until_freed;
use super::{COMMIT, a_machine_whose_profile_is, measured, pointed_at, profile};

/// What the log knows the link a measure reads as.
const HARNESS: &str = "the link of this machine's sessions' harness";

// A link whose reading isn't done within the wait a machine's own
// measure gives it, a second, says nothing for that measure, and
// the log is told why; while that reading is out a measure says
// nothing and begins no reading more, be it asked of the link
// alone or of the whole machine. Once it ends the link is read
// anew, by a reading of its own, and the log is told once that the
// outage ended. A reading made on its measure's own thread fails
// this case at once. How long a measure made while a reading is
// out takes is asked by no clock here.
#[test]
fn a_link_not_read_in_time_says_nothing_until_that_reading_ends_and_begins_no_other() {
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
    let (reads, measures) = (counted(&count), std::thread::current().id());
    let held = move |link: &Path| {
        assert_ne!(
            std::thread::current().id(),
            measures,
            "a link is read on a thread of its own, never on its measure's"
        );
        wait();
        reads(link)
    };
    let begun = || count.load(Ordering::SeqCst);
    let patience = Duration::from_secs(30);
    let commit = |read: Option<BuiltFrom>| read.map(|read| read.commit);

    let its_own = Sources::here().reads_within;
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
    free.ended();
    let anew = commit(BuiltFrom::starts_under_by(&link, patience, counted(&count)));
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

// The wait its sources say is the one the reading of the link is
// held to, at the seam a measure reads through: a reading that
// answers nothing until its case frees it is said as not done
// within that wait, so the wait itself decides nothing here. That
// a measure hands this seam its own sources is one line no case
// asks, as with its work disk's.
#[test]
fn the_seam_a_measure_reads_its_harness_link_through_waits_as_long_as_its_sources_say() {
    let home = tempfile::tempdir().expect("a folder");
    pointed_at(home.path(), COMMIT, None);
    let link = profile(home.path());
    let sources = Sources {
        reads_within: Duration::from_millis(3),
        ..a_machine_whose_profile_is(&link)
    };
    let (free, wait) = until_freed();
    let held = move |link: &Path| {
        wait();
        Looked::at(link)
    };

    assert_eq!(
        BuiltFrom::starts_under_from(&sources, held).map(|read| read.commit),
        None,
        "a link whose reading answers nothing until it is freed is none said"
    );
    let at = link.display();
    assert_eq!(
        crate::lines::said_holding(HARNESS),
        [format!(
            "{HARNESS} at {at} wasn't read within 3 ms, so its measure says none of it and \
             begins no other read until that one ends"
        )],
        "and the log is told the wait its sources said, never a machine's own second"
    );
    free.ended();
}
