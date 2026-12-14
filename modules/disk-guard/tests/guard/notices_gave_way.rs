//! The notice of a pass that gave way goes by how full its disk
//! measures, in its summary, its urgency and its words alike.

use crate::notices::{pass, status};
use disk_guard::band::Band;
use disk_guard::daemon::LastPass;
use disk_guard::giving_way::Way;
use disk_guard::notices::{Change, Notice, Urgency, change};
use std::path::PathBuf;

/// What is told as `gave`, a pass that gave way to a writers' hold,
/// ends its step on a disk the status holds as `disks` say.
fn told(disks: &[(&str, Band, u64)], gave: LastPass) -> Notice {
    let hold = Way::Mark(PathBuf::from("/run/holds/build"));
    let after = status(disks, Some(gave.gave_way(Some(&hold))));
    match change(&status(disks, None), &after) {
        Some(Change::Show(told)) => told,
        other => panic!("a pass that gave way was told as {other:?}"),
    }
}

/// The three things a notice is: its summary, its urgency and its body.
fn whole(notice: &Notice) -> (&str, Urgency, &str) {
    (&notice.summary, notice.urgency, &notice.body)
}

const AFTER: &str = "The guard comes back to this disk after what its pass gave way to: the \
                     writers' hold /run/holds/build keeps. Nothing is needed from you yet.";

const NEXT: &str = "Its pass gave way to the writers' hold /run/holds/build keeps. The guard \
                    takes this disk up again at its next pass.";

const HELP: &str = "Delete something you don't need meanwhile; disk-guard plan lists what's left.";

// A forecast aims a reach at nearly full on a disk that still measures
// filling, and a hold keeps the next one off such a disk, since a step
// judges a hold by the disk as measured. Told by the band the pass was
// aimed in, its notice said the guard takes the disk up at its next
// pass, which the hold it gave way to keeps off, under a summary that
// called a disk with a quarter of it free nearly full.
#[test]
fn a_pass_aimed_past_its_disk_s_measure_that_gave_way_is_told_by_the_measure() {
    let filling = [("/", Band::Filling, 250)];
    let aimed = LastPass {
        measured: Some(Band::Filling),
        ..pass(3.0, Band::NearlyFull, "stopped", 0)
    };
    for gave in [aimed, pass(3.0, Band::NearlyFull, "stopped", 0)] {
        let measured = gave.measured;
        assert_eq!(
            whole(&told(&filling, gave)),
            (
                "The disk is still filling",
                Urgency::Normal,
                format!("Nothing cleared, and only 250.0 GiB is free. {AFTER}").as_str()
            ),
            "a pass that gave way on a disk measuring filling, its own measures finding \
             {measured:?}, was told by the band it was aimed in"
        );
    }
}

// The status holds a disk as the step measured it, before its pass
// ran, and a reach on a filling disk heeds a hold and may run two
// hours: a writer can take the disk to critically full under it. Told
// by the status alone, the pass that then gave way was said to need
// nothing, on a disk whose saves may fail.
#[test]
fn a_pass_that_gave_way_on_a_disk_that_filled_under_it_is_told_by_its_own_measure() {
    let filled = LastPass {
        measured: Some(Band::CriticallyFull),
        ..pass(3.0, Band::CriticallyFull, "stopped", 0)
    };
    assert_eq!(
        whole(&told(&[("/", Band::Filling, 250)], filled)),
        (
            "The disk is still critically full",
            Urgency::Critical,
            format!("Nothing cleared, and only 250.0 GiB is free. {NEXT} {HELP}").as_str()
        ),
        "a disk its pass measured critically full was told by the step's measure from before"
    );
    // The worse of the two, whichever it is: a disk the step measured
    // nearly full is that, though its pass found it eased to filling.
    let eased = LastPass {
        measured: Some(Band::Filling),
        ..pass(3.0, Band::NearlyFull, "stopped", 0)
    };
    assert_eq!(
        whole(&told(&[("/", Band::NearlyFull, 20)], eased)),
        (
            "The disk is still nearly full",
            Urgency::Normal,
            format!(
                "Nothing cleared, and only 20.0 GiB is free. {NEXT} Nothing is needed from \
                 you yet."
            )
            .as_str()
        ),
        "a disk the step measured nearly full was told by its pass's milder measure"
    );
}

// A disk the step couldn't measure is in no status. Its pass is told
// by what the pass itself measured, and only a pass that measured
// nothing by the band it was aimed in, which is all that is known.
#[test]
fn a_pass_that_gave_way_on_a_disk_the_status_holds_none_of_is_told_by_the_pass() {
    let aimed = pass(3.0, Band::NearlyFull, "stopped", 0);
    assert_eq!(
        whole(&told(&[], aimed.clone())),
        (
            "The disk is still nearly full",
            Urgency::Normal,
            format!(
                "Nothing cleared, and only little is free. {NEXT} Nothing is needed from \
                 you yet."
            )
            .as_str()
        ),
        "a pass that measured nothing, on a disk in no status, wasn't told by its aim"
    );
    let measured = LastPass {
        measured: Some(Band::Filling),
        ..aimed
    };
    assert_eq!(
        whole(&told(&[], measured)),
        (
            "The disk is still filling",
            Urgency::Normal,
            format!("Nothing cleared, and only little is free. {AFTER}").as_str()
        ),
        "a pass that measured filling, on a disk in no status, wasn't told by that"
    );
}
