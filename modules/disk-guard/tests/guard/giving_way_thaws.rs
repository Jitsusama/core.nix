//! A pass that gives way to a writer's thaw: which writer of those
//! frozen for a disk, what else that writer waits on, and a disk no
//! step has measured since a pass gave way to it.

use crate::giving_way::{OTHER, at, other, short, space, waiting, writer};
use disk_guard::band::Band;
use disk_guard::giving_way::{Elsewhere, GivingWay, Waiting, Way, Writer};
use std::io;
use std::path::{Path, PathBuf};

// A writer taken with no record is thawed only once every disk it
// has a file open on has room. Given way to as the one disk its
// record names eased, a pass ended for a thaw its step then refused,
// once for each disk. A disk that won't measure is judged by the band
// it began the pass in, as its step judges it: read as short, one
// last measured with room kept the pass from a thaw its step would
// make. One nothing has measured isn't beside the pass, and its step
// holds the writer for it.
#[test]
fn a_pass_gives_way_to_a_thaw_once_each_disk_its_writer_waits_on_has_room() {
    let found = |also: &[&str], began: Band, waited: Option<Band>| {
        let named = Elsewhere {
            frozen: vec![waiting(also)],
            ..at("/thawing", false, Band::NearlyFull)
        };
        let beside = vec![named, at("/waited", false, began)];
        let read = move |path: &Path| match (path.to_str(), waited) {
            (Some("/waited"), Some(band)) => Ok(space(band)),
            (Some("/waited"), None) => Err(io::Error::other("unread")),
            _ => Ok(space(Band::Healthy)),
        };
        GivingWay::new(Band::Healthy, beside)
            .measured_by(Box::new(read))
            .looks()
    };
    let thaws = Some(Way::Thaw {
        path: PathBuf::from("/thawing"),
        writer: writer(),
    });
    let short = Band::NearlyFull;
    assert_eq!(
        [
            found(&["/waited"], short, Some(short)),
            found(&["/waited"], short, None),
            found(&["/unmeasured"], short, Some(Band::Healthy)),
            found(&["/waited"], short, Some(Band::Filling)),
            found(&["/waited"], Band::Filling, None),
            found(&[], short, Some(short)),
        ],
        [None, None, None, thaws.clone(), thaws.clone(), thaws],
        "a pass gave way to the thaw of a writer that waits on a disk nearly full \
         still, one nearly full as last measured that wouldn't measure, or one \
         nothing has measured; or gave none once the disk it waits on had room, as \
         it measured or as last measured where it wouldn't, or for a writer that \
         waits on no other"
    );
}

// The step thaws each writer frozen for a disk as its own disks
// ease. Held to the first frozen for the disk, one taken with no
// record that waits on a short disk kept the pass from the thaw of
// the next, which waits on none and which its step would make.
#[test]
fn a_pass_gives_way_to_the_thaw_of_the_first_writer_whose_disks_have_room() {
    let second = Writer {
        name: "second".to_owned(),
        unit: "second.scope".to_owned(),
    };
    let free = Waiting {
        writer: second.clone(),
        also: Vec::new(),
    };
    let beside = |frozen| {
        let named = Elsewhere {
            frozen,
            ..at("/thawing", false, Band::NearlyFull)
        };
        vec![named, at("/waited", false, Band::NearlyFull)]
    };
    let read = |path: &Path| match path.to_str() {
        Some("/waited") => Ok(space(Band::NearlyFull)),
        _ => Ok(space(Band::Healthy)),
    };
    let found = |frozen| {
        GivingWay::new(Band::Healthy, beside(frozen))
            .measured_by(Box::new(read))
            .looks()
    };
    let thaws = Way::Thaw {
        path: PathBuf::from("/thawing"),
        writer: second,
    };
    assert_eq!(
        [
            found(vec![waiting(&["/waited"]), free]),
            found(vec![waiting(&["/waited"])])
        ],
        [Some(thaws), None],
        "a pass beside a disk two writers are frozen for gave no way to the thaw of \
         the second, which waits on no other disk, or named the first, which waits \
         on one short still; or gave way for the first alone"
    );
}

// A step that can't measure a disk runs no pass on it and thaws by
// its band as last measured. A pass that gave way to such a disk
// once gives way to it no more until a step measures it: ended for
// it at every step the pass alone could read it, the pass cleared
// nothing of its own disk for as long. What a writer waits on is
// weighed by it all the same, as it measures now: the pass reads
// it where the step couldn't, and its read is the best word of
// what the step after will find. Where that step can't read it
// either it puts the thaw off and holds the writer for that disk,
// which is then the one given way to: one pass more, and no more.
#[test]
fn a_pass_gives_no_way_again_to_a_disk_no_step_has_measured_since_one_did() {
    let found = |beside: Vec<Elsewhere>, reads: Band| {
        GivingWay::new(Band::Healthy, beside)
            .measured_by(Box::new(move |path: &Path| match path.to_str() {
                Some(OTHER) => Ok(space(reads)),
                _ => Ok(space(Band::Healthy)),
            }))
            .looks()
    };
    let given = |began: Band, frozen: bool| Elsewhere {
        given: true,
        ..other(began, frozen)
    };
    let thawing = || Elsewhere {
        frozen: vec![waiting(&[OTHER])],
        ..at("/thawing", false, Band::NearlyFull)
    };
    let thaws = Way::Thaw {
        path: PathBuf::from("/thawing"),
        writer: writer(),
    };
    assert_eq!(
        [
            found(vec![other(Band::Healthy, false)], Band::NearlyFull),
            found(vec![given(Band::Healthy, false)], Band::NearlyFull),
            found(vec![given(Band::NearlyFull, true)], Band::Healthy),
            found(
                vec![thawing(), given(Band::NearlyFull, false)],
                Band::NearlyFull
            ),
            found(
                vec![thawing(), given(Band::NearlyFull, false)],
                Band::Healthy
            ),
        ],
        [Some(short()), None, None, None, Some(thaws)],
        "a pass gave way again to a disk one gave way to with no step's measure \
         since, grown short or for its writer's thaw; or a writer that waits on \
         such a disk wasn't weighed by what the disk measures now"
    );
}
