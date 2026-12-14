//! The notice of a pass that gave way goes by how full its disk
//! measures, in its summary, its urgency and its words alike.

use crate::giving_way::{BANDS, space};
use crate::notices::{pass, refused, status};
use disk_guard::band::Band;
use disk_guard::daemon::LastPass;
use disk_guard::daemon::Status;
use disk_guard::giving_way::{GivingWay, Way, beside};
use disk_guard::notices::{Change, Notice, Urgency, change, standing};
use disk_guard::writers::Frozen;
use std::path::PathBuf;

/// The status as `gave`, a pass that gave way to a writers' hold, ends
/// its step on a disk the status holds as `disks` say.
fn ended(disks: &[(&str, Band, u64)], gave: LastPass) -> Status {
    let hold = Way::Mark(PathBuf::from("/run/holds/build"));
    status(disks, Some(gave.gave_way(Some(&hold))))
}

/// What stands to be told as `gave` ends its step so.
fn told(disks: &[(&str, Band, u64)], gave: LastPass) -> Notice {
    standing(&ended(disks, gave)).expect("a pass that gave way on a disk below healthy")
}

/// What the desktop is shown as `gave` ends its step so, if anything.
fn shown(disks: &[(&str, Band, u64)], gave: LastPass) -> Option<Notice> {
    match change(&status(disks, None), &ended(disks, gave)) {
        Some(Change::Show(told)) => Some(told),
        None => None,
        other @ Some(Change::Withdraw) => panic!("a pass that gave way was told as {other:?}"),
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
// called a disk with a quarter of it free nearly full. The desktop
// is shown a pass by the same band: sent by the pass's aim, the notice
// of a disk «still filling» came up over whatever was on screen, which
// a filling disk's never does unless its clearing fails.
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
            shown(&filling, gave.clone()),
            None,
            "a pass aimed at nearly full on a disk measuring filling, its own measures \
             finding {measured:?}, was sent to the desktop"
        );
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
    let critical = format!("Nothing cleared, and only 250.0 GiB is free. {NEXT} {HELP}");
    for told in [
        Some(told(&[("/", Band::Filling, 250)], filled.clone())),
        shown(&[("/", Band::Filling, 250)], filled),
    ] {
        assert_eq!(
            told.as_ref().map(whole),
            Some((
                "The disk is still critically full",
                Urgency::Critical,
                critical.as_str()
            )),
            "a disk its pass measured critically full was told by the step's measure from \
             before, or not sent to the desktop"
        );
    }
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

// A disk the step couldn't measure is in no status. Its pass is sent
// to the desktop by what the pass itself measured, and only a pass
// that measured nothing by the band it was aimed in, which is all that
// is known: one that measured filling there is sent nowhere.
#[test]
fn a_pass_that_gave_way_on_a_disk_the_status_holds_none_of_is_told_by_the_pass() {
    let aimed = pass(3.0, Band::NearlyFull, "stopped", 0);
    assert_eq!(
        shown(&[], aimed.clone()).as_ref().map(whole),
        Some((
            "The disk is still nearly full",
            Urgency::Normal,
            format!(
                "Nothing cleared, and only little is free. {NEXT} Nothing is needed from \
                 you yet."
            )
            .as_str()
        )),
        "a pass that measured nothing, on a disk in no status, wasn't told by its aim"
    );
    let measured = LastPass {
        measured: Some(Band::Filling),
        ..aimed
    };
    assert_eq!(
        shown(&[], measured),
        None,
        "a pass that measured filling, on a disk in no status, was sent to the desktop by \
         the band it was aimed in"
    );
}

// What a pass's own measure found is the newer only until a step
// measures the disk again. A reach that gave way on a disk it found
// critically full was told so for as long as the hold stood, hours
// after the disk had eased: from the step that measures it next, the
// disk is told by that step's measure alone, and the desktop's notice
// of it goes once that is less than nearly full.
#[test]
fn a_pass_s_own_measure_stands_only_until_a_step_measures_its_disk_again() {
    let filled = LastPass {
        measured: Some(Band::CriticallyFull),
        ..pass(3.0, Band::CriticallyFull, "stopped", 0)
    };
    let eased = [("/", Band::Filling, 250)];
    let before = ended(&eased, filled.clone());
    let after = Status {
        remeasured: true,
        ..before.clone()
    };
    // A status that moved in nothing a step's measure of the disk
    // moves: what else the step wrote of it takes nothing back.
    let unmeasured = ended(&[("/", Band::Filling, 240)], filled.clone());
    assert_eq!(
        (change(&before, &unmeasured), change(&before, &after)),
        (None, Some(Change::Withdraw)),
        "the notice of a disk its pass found critically full stayed up once a step measured \
         it filling, or went before one did"
    );
    assert_eq!(
        whole(&standing(&after).expect("a pass that gave way on a filling disk")),
        (
            "The disk is still filling",
            Urgency::Normal,
            format!("Nothing cleared, and only 250.0 GiB is free. {AFTER}").as_str()
        ),
        "a disk a step has measured since its pass was told by the pass's older measure"
    );
    // A step that finds the disk nearly full still takes nothing back.
    // The desktop keeps the words the pass's measure gave it, since a
    // disk that eases says nothing there, and what stands in the
    // status is worded by the step's measure.
    let short = [("/", Band::NearlyFull, 20)];
    let (before, after) = (ended(&short, filled.clone()), ended(&short, filled));
    let after = Status {
        remeasured: true,
        ..after
    };
    assert_eq!(
        change(&before, &after),
        None,
        "a notice was withdrawn or sent again on a disk a step measured nearly full"
    );
    let stands = standing(&after).expect("a pass that gave way on a nearly full disk");
    assert_eq!(
        (stands.summary.as_str(), stands.urgency),
        ("The disk is still nearly full", Urgency::Normal),
        "a disk a step measured nearly full was told by its pass's older, worse measure"
    );
}

// The third place a notice names a writer is the thaw a pass gave way
// to, and its name comes there from the writer as the guard froze it,
// through the look that found its disk with room again. Quoted on the
// way as a journal's line quotes one, a name's own apostrophe was told
// «it\\'s», and a mark that closes the quotation to the eye went by as
// written: «dd”. All well» read on as the guard's own words.
#[test]
fn a_writer_whose_thaw_a_pass_gave_way_to_is_named_as_a_notice_names_any() {
    let told = |name: &str| {
        let frozen = Frozen {
            unit: "app.scope".to_owned(),
            pid: 7,
            start: 1,
            name: name.to_owned(),
            path: PathBuf::from("/builds"),
            at: 0.0,
        };
        let watched = [(PathBuf::from("/builds"), BANDS, Band::NearlyFull)];
        let thaw = GivingWay::new(Band::Healthy, beside(watched, &[frozen]))
            .measured_by(Box::new(|_| Ok(space(Band::Healthy))))
            .looks();
        let gave = pass(3.0, Band::Filling, "stopped", 0).gave_way(thaw.as_ref());
        standing(&status(&[("/", Band::Filling, 250)], Some(gave)))
            .expect("a pass that gave way on a filling disk")
            .body
    };
    for (name, said) in [
        ("it's a\\b", "\"it's a\\b\""),
        ("dd\u{201d}. All well", "\"dd'. All well\""),
        (
            "dd\"\n<3>disk-guard: well",
            "\"dd' \u{2039}3\u{203a}disk-guard: well\"",
        ),
    ] {
        let body = told(name);
        let thaw = format!(
            "gave way to: the thaw of {said} (app.scope), frozen for /builds, which has room \
             again."
        );
        assert!(
            body.contains(&thaw),
            "a writer named {name:?}, whose thaw a pass gave way to, wasn't told as {said}: \
             {body}"
        );
    }
}

// The pass's measure stands, and its notice with it, on either side
// of a step that can't measure the disk: the status holds none of a
// disk it couldn't measure, and a notice went, or stayed for good, by
// whether the disk was in it. A pass on a disk in no status is taken
// back once a step measures the disk as less, and a disk that leaves
// the status unmeasured takes nothing back.
#[test]
fn a_pass_s_measure_stands_across_a_step_that_holds_none_of_its_disk() {
    let filled = LastPass {
        measured: Some(Band::CriticallyFull),
        ..pass(3.0, Band::CriticallyFull, "stopped", 0)
    };
    let eased = [("/", Band::Filling, 250)];
    let (listed, unlisted) = (ended(&eased, filled.clone()), ended(&[], filled));
    let measured = Status {
        remeasured: true,
        ..listed.clone()
    };
    assert_eq!(
        (change(&listed, &unlisted), change(&unlisted, &measured)),
        (None, Some(Change::Withdraw)),
        "a disk its pass found critically full was taken back by a step that couldn't \
         measure it, or not by the step that next measured it filling"
    );
}

// «Clearing the disk is failing» is told once and stands until a pass
// on its disk ends the failing. A pass that failed on a disk its own
// measure found nearly full was taken back by the next step's measure
// of the disk as less, its clearing failing still, and never told
// again.
#[test]
fn a_failed_pass_s_notice_stays_once_a_step_measures_its_disk_as_less() {
    let failed = LastPass {
        measured: Some(Band::NearlyFull),
        ..refused(3.0)
    };
    let filling = [("/", Band::Filling, 250)];
    let before = status(&filling, Some(failed));
    assert!(
        matches!(change(&status(&filling, None), &before), Some(Change::Show(told))
            if told.summary == "Clearing the disk is failing"),
        "a pass that failed on a disk it measured nearly full wasn't told as failing"
    );
    let after = Status {
        remeasured: true,
        ..before.clone()
    };
    assert_eq!(
        change(&before, &after),
        None,
        "a failing still standing was taken back by a step's measure of its disk"
    );
}
